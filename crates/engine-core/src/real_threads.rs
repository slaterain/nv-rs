//! Real threads (the default in play, `NV_THREADS=real`; ADR-0015, migration steps 5, 7, 8 and 9):
//! the game's threads run side by side on their own cores, as they do in the original, instead
//! of one at a time on the stepped host ([`crate::thread_host`]: `NV_THREADS=stepped`, the
//! engine's own default and the reference mode for tests, recordings and traces).
//!
//! **Per-thread context, shared world (step 5).** Each game thread runs on its own OS thread with
//! its own [`Engine`]: its registers live in its Rust frames as before, and the engine holds its
//! call stack, call cache, TLS block, guest stack for locals, x87 control word (the FPU register
//! of its OS thread, loaded from its TLS block), thread-local storage values, last-error code and
//! clock reading ([`Ctx`], [`Engine::real`]). What they share: guest memory (each engine holds a
//! view of the one memory, `Mem::start_sharing`: the same block, so loads and stores are the same
//! instructions as before), the kernel objects (`Engine::kernel`, one table every engine points
//! at, changed only under the kernel lock below), the function table (each engine has a copy made
//! from a template at start; functions registered later reach every engine, [`registered`]) and
//! the clock (every engine counts from the same real-time mark). The main thread's engine is the
//! host's own; the host touches it only between frames, as with stepped threads.
//!
//! **Real synchronisation (step 7).** The exe has no inline `lock`-prefixed instruction and no
//! memory `xchg` outside the C runtime's exception-handler cache lock (`0127073c`, counted over the
//! unpacked exe's code, measure/real-threads): every interlocked operation of the game goes
//! through the `Interlocked*` imports, which here are real atomic operations on the guest word
//! (sequentially consistent, as `lock`-prefixed instructions are; a word not 4-aligned is
//! serialised by a lock of its own). Critical sections keep their owner, holds, waiters and spin
//! count in their own guest `RTL_CRITICAL_SECTION` words, as Windows does: an uncontended enter
//! or leave is one atomic operation on the section and touches nothing shared; a contended enter
//! spins the section's spin count, then parks until the leave wakes it. `TlsGetValue`,
//! `TlsSetValue`, `GetCurrentThreadId`, `GetLastError` and `SetLastError` answer from the calling
//! thread's context, and so do `FlsGetValue` and `FlsSetValue` (found by name; the C runtime reads
//! its per-thread data through them on every thread); none of them takes the kernel lock. `Sleep`
//! sleeps for real (`Sleep(0)` yields). Events, semaphores and thread handles stay in the kernel
//! table: a wait checks them under the kernel lock and, when not signalled, the thread parks; a
//! change of an object (`SetEvent`, `ReleaseSemaphore`, a thread's end:
//! `thread_host::signal_object`) wakes only the threads waiting on that object, as Windows wakes
//! them. (Waking every waiter at every change kept about 12 cores busy in Goodsprings.)
//!
//! **Allocator and platform locks (step 8).** The heap (and the asked sizes `_msize` reads) is
//! behind one lock (`Mem`'s shared state). Every other platform function, the Direct3D 9, sound,
//! file, window and process ones, runs under one re-entrant kernel lock ([`locked_call`]), so the
//! platform layer's state (`Kernel::platform`) is changed by one thread at a time. The exe creates
//! its Direct3D device with `D3DCREATE_MULTITHREADED` (behaviour flags 0x54, `d3dxreal.rs`'s
//! `GAME_BEHAVIOR`), so the device itself serialises calls too; the lock keeps the platform's own
//! bookkeeping right. Pure functions are left outside it: the clock imports and D3DX's matrix,
//! vector and plane maths. The Direct3D 9 device and its objects (the layer's `device_calls`,
//! about 7,000 calls a frame) take a lock of their own instead, the device lock
//! ([`device_call`]); kernel-locked code that reaches the device's state takes it inside the
//! kernel lock ([`device_guard`]). **Lock order: the kernel lock, then the device lock; never the
//! kernel lock while the device lock is held.** Device functions touch no kernel object and no
//! last-error code, so they never need the kernel lock; their state is the layer's device state,
//! behind a pointer of its own (`Engine::device`, `units::platform::DeviceRef`), so they never
//! make a reference to the kernel either.
//!
//! **The host (step 9).** [`start`] turns real threads on for an engine before the game's `main`
//! runs; from then on `CreateThread` starts a real OS thread at once (or at `ResumeThread` to 0).
//! A thread that stops (an untranslated function, a fault) ends the run at main's next frame end,
//! naming the thread. **Diagnostics force stepped threads** (R6): a trace, a recording, a profile,
//! the heap census, the touch census, a watch, a per-call hook: [`start`] refuses and the run goes
//! on stepped. Three run with real threads: the block check (`NV_BLOCK_CHECK`; it sees allocations
//! and frees, each named with its thread, not stores), `NV_REAL_DUMP` ([`dump_threads`]; with
//! `NV_HANG_DUMP=SECS` also printed when main begins no frame for SECS seconds, [`watch_for_hangs`]) and
//! `NV_LOCK_STATS` (each frame's waits for the locks, [`LockStats`]).
//!
//! **Page-table changes.** Mapping pages is safe while other threads run (the page is committed
//! before the table says so). Handing pages back to the system is not: another thread may be
//! between its page test and its access. So unmapped pages stay committed (marked kept) and go
//! back only at a barrier ([`World::barrier`]): every game thread stopped at a safe point (a
//! platform call, an interlocked operation, a wait or sleep), done by the host between frames when
//! enough pages wait (`HAND_BACK_AT`).
//!
//! **What Rust's model says.** Two threads that access the same guest bytes without the game's
//! own synchronisation, one of them writing, are a data race: undefined behaviour in Rust's and
//! LLVM's model, where the original's races were defined by the processor (`mem.rs`, "Threads").
//! We rely on LLVM emitting plain moves for raw-pointer accesses and moving none across a call it
//! cannot see through; the game's synchronisation is such calls. A loop in typed code that waits
//! on guest memory must make such a call (docs/ENGINE_CRATE.md, "A risk for later").

use crate::abi::{AbiFn, Ret};
use crate::engine::AddrMap;
use crate::ptr::Ptr;
use crate::thread_host::{RunState, Signalled, ThreadHost, MAIN_THREAD_ID};
use crate::Engine;
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

#[path = "real_sync.rs"]
mod sync;
pub(crate) use sync::{handle_closed, sync_object, take_all_sync};

/// The kept pages over the limit that make the host hand them back at a frame's end (64 MB): a
/// barrier is a few hundred microseconds, so not every frame.
pub(crate) const HAND_BACK_AT: usize = 16384;

/// The synchronisation imports real threads replace with their own ([`sync_import`]).
const SYNC_IMPORTS: [&str; 17] = [
    "InterlockedIncrement",
    "InterlockedDecrement",
    "InterlockedExchange",
    "InterlockedExchangeAdd",
    "InterlockedCompareExchange",
    "TlsGetValue",
    "TlsSetValue",
    "GetCurrentThreadId",
    "GetLastError",
    "SetLastError",
    "EnterCriticalSection",
    "LeaveCriticalSection",
    "TryEnterCriticalSection",
    "InitializeCriticalSection",
    "DeleteCriticalSection",
    "InitializeCriticalSectionAndSpinCount",
    "Sleep",
];

/// Imports that only read the calling thread's clock or work on guest memory they are given:
/// they run outside the kernel lock as they are.
fn unlocked_import(name: &str) -> bool {
    matches!(
        name,
        "GetTickCount" | "timeGetTime" | "QueryPerformanceCounter" | "QueryPerformanceFrequency"
    ) || name.starts_with("D3DXMatrix")
        || name.starts_with("D3DXVec")
        || name.starts_with("D3DXPlane")
}

/// The bytes of a real game thread's OS stack, as the stepped host's coroutines have.
const THREAD_STACK: usize = 64 << 20;

fn guard<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn wait<'a, T>(cv: &Condvar, g: MutexGuard<'a, T>) -> MutexGuard<'a, T> {
    cv.wait(g).unwrap_or_else(PoisonError::into_inner)
}

fn wait_for<'a, T>(cv: &Condvar, g: MutexGuard<'a, T>, t: Duration) -> MutexGuard<'a, T> {
    cv.wait_timeout(g, t)
        .unwrap_or_else(PoisonError::into_inner)
        .0
}

thread_local! {
    /// This OS thread's token for the kernel lock's owner word (never 0).
    static TOKEN: u64 = {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        NEXT.fetch_add(1, Ordering::Relaxed)
    };
    /// Whether this OS thread is counted as running game code ([`World::enter_guest`]).
    static COUNTED: Cell<bool> = const { Cell::new(false) };
    /// This OS thread runs a game thread other than main ([`run_thread`]); [`LockStats`] counts
    /// its waits apart from main's (and the host's).
    static GAME_THREAD: Cell<bool> = const { Cell::new(false) };
    /// This OS thread's game thread id for the kernel lock's holder word (0: main or the host).
    static GAME_ID: Cell<u32> = const { Cell::new(0) };
}

/// [`LockStats`]' row for this OS thread: 0 the main thread (or the host's), 1 another game thread.
fn role() -> usize {
    usize::from(GAME_THREAD.with(Cell::get))
}

/// Whether the running OS thread runs a game thread other than main (the hitch log's counters, `crate::hitch`).
#[inline]
pub fn on_other_game_thread() -> bool {
    GAME_THREAD.with(Cell::get)
}

/// Whether a wait here is timed: `NV_LOCK_STATS` is on, or the hitch log counts main's waits (this is main).
#[inline]
fn timed_wait() -> bool {
    lock_stats().is_some() || (crate::hitch::on() && role() == 0)
}

/// Main waited `d` for `kind` at `site` (the hitch log's counts; nothing for another game thread or with it off).
#[inline]
fn hitch_wait(kind: crate::hitch::WaitKind, site: u32, d: Duration) {
    if role() == 0 && crate::hitch::on() {
        crate::hitch::main_wait(kind, site, d.as_nanos().min(u128::from(u64::MAX)) as u64);
    }
}

/// One kind of wait in [`LockStats`]: the time, how many and the longest, since the last frame.
#[derive(Default)]
struct WaitSum {
    ns: AtomicU64,
    count: AtomicU64,
    max_ns: AtomicU64,
}

impl WaitSum {
    fn add(&self, d: Duration) {
        let ns = d.as_nanos().min(u128::from(u64::MAX)) as u64;
        self.ns.fetch_add(ns, Ordering::Relaxed);
        self.count.fetch_add(1, Ordering::Relaxed);
        self.max_ns.fetch_max(ns, Ordering::Relaxed);
    }

    /// The sums since the last take, in microseconds (time, count, longest), and a new start.
    fn take(&self) -> (u64, u64, u64) {
        (
            self.ns.swap(0, Ordering::Relaxed) / 1000,
            self.count.swap(0, Ordering::Relaxed),
            self.max_ns.swap(0, Ordering::Relaxed) / 1000,
        )
    }
}

/// `NV_LOCK_STATS=FILE` (a diagnostic of real threads): per main frame, how long the main thread
/// and the other game threads waited for the kernel lock, for critical sections (all behind one
/// table and one condition variable), for kernel objects (events, semaphores, threads) and in
/// sleeps; how many section leaves woke waiters and how many of those waiters found the section
/// still held; and how long the host held the kernel lock between frames. One line a frame
/// ([`Ctx::frame_ended`]), in microseconds.
/// Waits by (kind, site, argument): nanoseconds and count ([`LockStats::sites`]).
type SiteTable = std::collections::HashMap<(u8, u32, u32), (u64, u32)>;

struct LockStats {
    kernel: [WaitSum; 2],
    /// Waits for the device lock ([`World::device`]: the Direct3D 9 device's calls), apart from the
    /// kernel lock's: main, others.
    device: [WaitSum; 2],
    section: [WaitSum; 2],
    object: [WaitSum; 2],
    sleep: [WaitSum; 2],
    notifies: AtomicU64,
    spurious: AtomicU64,
    /// How many times a thread blocked on objects woke ([`World::wait_for_objects`]): main, others.
    wakes: [AtomicU64; 2],
    host_hold: WaitSum,
    host_since: Mutex<Option<std::time::Instant>>,
    /// The host's frame-end barrier (every game thread stopped at a safe point to hand kept pages
    /// back, [`World::frame_ended`]): how long main waited in it.
    barrier: WaitSum,
    /// This frame's sleeps and object waits by the game function that made them (the caller on the call
    /// stack), with the sleep's milliseconds or the object (main) or the thread's id: ns and count. A frame
    /// whose main-thread waits passed [`SITE_FRAME_MS`] writes them to the `.sites` file beside the
    /// statistics ([`LockStats::wait_at`]).
    sites: Mutex<SiteTable>,
    sites_out: Mutex<Option<std::io::BufWriter<std::fs::File>>>,
    out: Mutex<std::io::BufWriter<std::fs::File>>,
    frames: AtomicU64,
}

/// Whether `NV_LOCK_STATS` is on ([`LockStats`]).
pub(crate) fn lock_stats_on() -> bool {
    lock_stats().is_some()
}

/// [`LockStats`] when `NV_LOCK_STATS` names a file that could be made; read once.
fn lock_stats() -> Option<&'static LockStats> {
    static STATS: std::sync::OnceLock<Option<LockStats>> = std::sync::OnceLock::new();
    STATS
        .get_or_init(|| {
            let path = std::env::var_os("NV_LOCK_STATS")?;
            let file = std::fs::File::create(&path)
                .map_err(|why| eprintln!("NV_LOCK_STATS: {}: {why}", path.to_string_lossy()))
                .ok()?;
            let mut out = std::io::BufWriter::new(file);
            use std::io::Write;
            let _ = writeln!(
                out,
                "frame\tclock_us\tmain_kernel_us\tmain_kernel_n\tmain_kernel_max_us\tgame_kernel_us\t\
                 game_kernel_n\tgame_kernel_max_us\tmain_section_us\tmain_section_n\t\
                 main_section_max_us\tgame_section_us\tgame_section_n\tgame_section_max_us\t\
                 main_object_us\tmain_object_n\tmain_object_max_us\tgame_object_us\t\
                 game_object_n\tgame_object_max_us\tmain_sleep_us\tmain_sleep_n\tgame_sleep_us\t\
                 game_sleep_n\tsection_notifies\tsection_spurious\thost_hold_us\tmain_wakes\tgame_wakes\t\
                 barrier_us\tmain_device_us\tmain_device_n\tmain_device_max_us\tgame_device_us\t\
                 game_device_n\tgame_device_max_us"
            );
            Some(LockStats {
                kernel: Default::default(),
                device: Default::default(),
                section: Default::default(),
                object: Default::default(),
                sleep: Default::default(),
                notifies: AtomicU64::new(0),
                spurious: AtomicU64::new(0),
                wakes: Default::default(),
                host_hold: WaitSum::default(),
                barrier: WaitSum::default(),
                sites: Mutex::new(std::collections::HashMap::new()),
                sites_out: Mutex::new(
                    std::fs::File::create(format!("{}.sites", path.to_string_lossy()))
                        .ok()
                        .map(std::io::BufWriter::new),
                ),
                host_since: Mutex::new(None),
                out: Mutex::new(out),
                frames: AtomicU64::new(0),
            })
        })
        .as_ref()
}

/// A frame whose main-thread sleeps and object waits passed this (ms) writes them by site ([`LockStats::sites`]).
const SITE_FRAME_MS: u64 = 50;

/// The game function that called the running import: the caller on `e`'s call stack (0 when none).
fn wait_site(e: &Engine) -> u32 {
    e.call_stack.iter().rev().nth(1).copied().unwrap_or(0)
}

impl LockStats {
    /// A wait of `kind` made by `site`: main's sleep of `arg` ms (0) or object wait on handle `arg` (1), or a
    /// game thread's sleep (2) or object wait (3), `arg` its id.
    fn wait_at(&self, kind: u8, site: u32, arg: u32, d: Duration) {
        let ns = d.as_nanos().min(u128::from(u64::MAX)) as u64;
        let mut sites = guard(&self.sites);
        let at = sites.entry((kind, site, arg)).or_insert((0, 0));
        at.0 += ns;
        at.1 += 1;
    }

    /// Main's frame ended (the host took the kernel lock): the frame's line, and the hold starts.
    fn frame_ended(&self, clock_us: u64) {
        use std::io::Write;
        let frame = self.frames.fetch_add(1, Ordering::Relaxed) + 1;
        let mut line = format!("{frame}\t{clock_us}");
        for sums in [&self.kernel, &self.section, &self.object] {
            for s in sums {
                let (us, n, max) = s.take();
                line.push_str(&format!("\t{us}\t{n}\t{max}"));
            }
        }
        for s in &self.sleep {
            let (us, n, _) = s.take();
            line.push_str(&format!("\t{us}\t{n}"));
        }
        let (hold, _, _) = self.host_hold.take();
        line.push_str(&format!(
            "\t{}\t{}\t{hold}\t{}\t{}",
            self.notifies.swap(0, Ordering::Relaxed),
            self.spurious.swap(0, Ordering::Relaxed),
            self.wakes[0].swap(0, Ordering::Relaxed),
            self.wakes[1].swap(0, Ordering::Relaxed)
        ));
        line.push_str(&format!("\t{}", self.barrier.take().0));
        for s in &self.device {
            let (us, n, max) = s.take();
            line.push_str(&format!("\t{us}\t{n}\t{max}"));
        }
        let sites = std::mem::take(&mut *guard(&self.sites));
        let main_ns: u64 = sites
            .iter()
            .filter(|(k, _)| k.0 < 2)
            .map(|(_, v)| v.0)
            .sum();
        if main_ns > SITE_FRAME_MS * 1_000_000 {
            if let Some(out) = guard(&self.sites_out).as_mut() {
                let mut rows: Vec<_> = sites.into_iter().collect();
                rows.sort_by_key(|r| std::cmp::Reverse(r.1 .0));
                for ((kind, site, arg), (ns, n)) in rows.into_iter().take(24) {
                    let what = [
                        "main sleep ms",
                        "main object",
                        "game sleep thread",
                        "game object thread",
                    ][usize::from(kind)];
                    let ms = ns as f64 / 1e6;
                    let _ = writeln!(out, "{frame}\t{what}\t{site:08x}\t{arg:x}\t{ms:.1}\t{n}");
                }
                let _ = out.flush();
            }
        }
        let mut out = guard(&self.out);
        let _ = writeln!(out, "{line}");
        if frame % 60 == 0 {
            let _ = out.flush();
        }
        drop(out);
        *guard(&self.host_since) = Some(std::time::Instant::now());
    }

    /// The host gives the kernel lock back for main's next frame.
    fn frame_begins(&self) {
        if let Some(t) = guard(&self.host_since).take() {
            self.host_hold.add(t.elapsed());
        }
    }
}

fn token() -> u64 {
    TOKEN.with(|t| *t)
}

/// Who held the kernel lock when a wait of main's passed a millisecond ([`KernelLock::acquire_here`]): its game
/// thread id, the platform function it took the lock for, its processor time then and when that was.
struct Seen {
    thread: u32,
    call: u32,
    /// [`KernelLock::holder_site`] then (0: none).
    site: usize,
    /// What the holder was waiting for on the render thread then (`thread_cpu::render_wait_of`).
    render_wait: u32,
    cpu_ns: Option<u64>,
    at: std::time::Instant,
}

/// A platform function's name for the hitch log: its import name, else its kind of platform code and the offset in
/// that kind's range (a COM object's method: "DirectShow platform object +0x30"), else empty.
fn call_words(w: &World, call: u32) -> String {
    if call == 0 {
        return String::new();
    }
    if let Some(name) = w.import_names.get(&call) {
        return name.to_string();
    }
    crate::profile::platform_kind(call).map_or_else(String::new, |(kind, base)| {
        format!("{kind} +{:#x}", call - base)
    })
}

/// A [`KernelLock::holder_site`] number as `file:line` (empty for 0).
fn site_words(site: usize) -> String {
    if site == 0 {
        return String::new();
    }
    // SAFETY: only `kernel_guard` stores it, from a `&'static Location<'static>`.
    let at = unsafe { &*(site as *const std::panic::Location<'static>) };
    format!("{}:{}", at.file(), at.line())
}

/// The kernel lock: re-entrant (a platform function that calls game code that calls another
/// takes it again), released whole by a wait ([`KernelLock::wait_change`]), whose condition
/// variable every change of an object's state wakes.
struct KernelLock {
    /// The holder's [`token`], 0 when free.
    owner: AtomicU64,
    /// How many times the holder holds it (only the holder changes it).
    depth: AtomicU32,
    /// Threads waiting to take it.
    waiters: AtomicU32,
    /// An object's state changed while it was held ([`Ctx::changed`]): its release wakes waiters.
    dirty: AtomicBool,
    m: Mutex<()>,
    free: Condvar,
    changed: Condvar,
    /// The holder's game thread id (0: main or the host) and the platform function it took the lock for (0:
    /// outside one), for the hitch log's naming of a long wait of main's ([`crate::hitch::LockHolder`]). Set by
    /// the holder only, relaxed: a waiter reads them as a hint.
    holder: AtomicU32,
    holder_call: AtomicU32,
    /// Where outside a platform call the holder took it ([`kernel_guard`]'s caller, a `&'static Location` as a
    /// number; 0: none), and how many times it has been taken (the holder counts each first take): a waiter tells
    /// one long hold from many short ones by it.
    holder_site: AtomicUsize,
    takes: AtomicU32,
    /// The device lock ([`World::device`]): its waits count apart in [`LockStats`].
    device: bool,
}

impl KernelLock {
    fn new() -> Self {
        Self::made(false)
    }

    /// The device lock: as the kernel lock, its waits counted apart.
    fn device() -> Self {
        Self::made(true)
    }

    fn made(device: bool) -> Self {
        KernelLock {
            device,
            owner: AtomicU64::new(0),
            depth: AtomicU32::new(0),
            holder: AtomicU32::new(0),
            holder_call: AtomicU32::new(0),
            holder_site: AtomicUsize::new(0),
            takes: AtomicU32::new(0),
            waiters: AtomicU32::new(0),
            dirty: AtomicBool::new(false),
            m: Mutex::new(()),
            free: Condvar::new(),
            changed: Condvar::new(),
        }
    }

    fn held_here(&self) -> bool {
        self.owner.load(Ordering::Relaxed) == token()
    }

    /// Takes it (again, when this thread holds it). A safe point for the barrier.
    fn lock(&self, w: &World) {
        let me = token();
        if self.owner.load(Ordering::Relaxed) == me {
            self.depth
                .store(self.depth.load(Ordering::Relaxed) + 1, Ordering::Relaxed);
            return;
        }
        w.safe_point();
        if self
            .owner
            .compare_exchange(0, me, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            let was = w.leave_guest();
            self.acquire(me, w);
            if was {
                w.enter_guest();
            }
        }
        self.depth.store(1, Ordering::Relaxed);
        self.holder
            .store(GAME_ID.with(Cell::get), Ordering::Relaxed);
        self.holder_call.store(0, Ordering::Relaxed);
        self.holder_site.store(0, Ordering::Relaxed);
        // Only the holder writes it: a plain load and store, no atomic read-modify-write.
        self.takes.store(
            self.takes.load(Ordering::Relaxed).wrapping_add(1),
            Ordering::Relaxed,
        );
    }

    /// Waits until it is free and takes it (not held by this thread). With `NV_LOCK_STATS` the
    /// wait is counted ([`LockStats`]).
    #[cold]
    fn acquire(&self, me: u64, w: &World) {
        let started = timed_wait().then(std::time::Instant::now);
        // Main's waits for the kernel lock name their holder when they pass a millisecond.
        let named = started.is_some() && role() == 0 && !self.device && crate::hitch::on();
        let takes_before = self.takes.load(Ordering::Relaxed);
        let seen = self.acquire_here(me, named.then_some(w.run));
        if let (Some(t), Some(seen)) = (started, seen) {
            let cpu_ns = seen
                .cpu_ns
                .zip(crate::thread_cpu::cpu_ns(w.run, seen.thread))
                .map(|(before, after)| after.saturating_sub(before));
            let call_name = call_words(w, seen.call);
            crate::hitch::lock_holder(
                w.run,
                crate::hitch::LockHolder {
                    section: 0,
                    thread: seen.thread,
                    start: crate::thread_cpu::start_of(w.run, seen.thread),
                    call: seen.call,
                    call_name,
                    wait_ns: t.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64,
                    measured_ns: seen.at.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64,
                    cpu_ns,
                    site: site_words(seen.site),
                    render_wait: seen.render_wait,
                    // Other threads' takes while main waited (this one's own comes after): 0 is one long hold.
                    handoffs: self
                        .takes
                        .load(Ordering::Relaxed)
                        .wrapping_sub(takes_before),
                },
            );
        }
        if let Some(t) = started {
            let d = t.elapsed();
            if let Some(s) = lock_stats() {
                let sums = if self.device { &s.device } else { &s.kernel };
                sums[role()].add(d);
            }
            use crate::hitch::WaitKind;
            let kind = if self.device {
                WaitKind::DeviceLock
            } else {
                WaitKind::KernelLock
            };
            hitch_wait(kind, 0, d);
        }
    }

    /// Spins, then parks until it takes the lock. With `named` (main's timed wait for the kernel lock), a wait
    /// still going after [`crate::hitch::HOLDER_WAIT_NS`] notes who holds the lock then and that thread's
    /// processor time ([`Seen`]); otherwise nothing is read.
    fn acquire_here(&self, me: u64, named: Option<usize>) -> Option<Seen> {
        for _ in 0..64 {
            std::hint::spin_loop();
            if self.owner.load(Ordering::Relaxed) == 0
                && self
                    .owner
                    .compare_exchange(0, me, Ordering::Acquire, Ordering::Relaxed)
                    .is_ok()
            {
                return None;
            }
        }
        let mut g = guard(&self.m);
        self.waiters.fetch_add(1, Ordering::SeqCst);
        let parked = std::time::Instant::now();
        let mut seen = None;
        while self
            .owner
            .compare_exchange(0, me, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            if let Some(run) = named.filter(|_| seen.is_none()) {
                let left = Duration::from_nanos(crate::hitch::HOLDER_WAIT_NS)
                    .saturating_sub(parked.elapsed());
                if !left.is_zero() {
                    g = wait_for(&self.free, g, left);
                    continue;
                }
                let thread = self.holder.load(Ordering::Relaxed);
                seen = Some(Seen {
                    thread,
                    call: self.holder_call.load(Ordering::Relaxed),
                    site: self.holder_site.load(Ordering::Relaxed),
                    render_wait: crate::thread_cpu::render_wait_of(run, thread),
                    cpu_ns: crate::thread_cpu::cpu_ns(run, thread),
                    at: std::time::Instant::now(),
                });
            }
            g = wait(&self.free, g);
        }
        self.waiters.fetch_sub(1, Ordering::SeqCst);
        seen
    }

    /// Gives one hold back; the last wakes the waiters of a change made under it and one thread
    /// waiting to take it.
    fn unlock(&self) {
        let depth = self.depth.load(Ordering::Relaxed) - 1;
        self.depth.store(depth, Ordering::Relaxed);
        if depth > 0 {
            return;
        }
        // Only the holder sets it, so a plain load answers for the common case (nothing changed)
        // without an atomic exchange on every release.
        if self.dirty.load(Ordering::Relaxed) {
            self.dirty.store(false, Ordering::Relaxed);
            let _g = guard(&self.m);
            self.changed.notify_all();
        }
        self.owner.store(0, Ordering::SeqCst);
        if self.waiters.load(Ordering::SeqCst) > 0 {
            let _g = guard(&self.m);
            self.free.notify_one();
        }
    }

    /// Gives every hold of this thread back, answering how many (none when it holds none) and what the holder was
    /// in ([`Holds`]).
    fn release_all(&self) -> Holds {
        if !self.held_here() {
            return Holds::default();
        }
        let held = Holds {
            depth: self.depth.load(Ordering::Relaxed),
            call: self.holder_call.load(Ordering::Relaxed),
            site: self.holder_site.load(Ordering::Relaxed),
        };
        self.depth.store(1, Ordering::Relaxed);
        self.unlock();
        held
    }

    /// Takes it again with the holds [`KernelLock::release_all`] gave back (nothing for none), and the platform
    /// function and port code site the holder was in then: a call that gives the lock back part way (a decode
    /// outside it, a wait) is still named by the hitch log when it works under the lock again.
    fn take_again(&self, w: &World, held: Holds) {
        if held.depth > 0 {
            self.lock(w);
            self.depth.store(held.depth, Ordering::Relaxed);
            self.holder_call.store(held.call, Ordering::Relaxed);
            self.holder_site.store(held.site, Ordering::Relaxed);
        }
    }

    /// Held by this thread: gives it back whole, waits until an object changes state (or
    /// `timeout`), and takes it again. The thread is not running game code meanwhile.
    fn wait_change(&self, w: &World, timeout: Option<Duration>) {
        let me = token();
        debug_assert!(self.held_here());
        let depth = self.depth.load(Ordering::Relaxed);
        let call = self.holder_call.load(Ordering::Relaxed);
        let site = self.holder_site.load(Ordering::Relaxed);
        let mut g = guard(&self.m);
        // Released while `m` is held, so a change made by the next holder is notified only once
        // this thread waits (it takes `m` to notify).
        if self.dirty.swap(false, Ordering::Relaxed) {
            self.changed.notify_all();
        }
        self.depth.store(0, Ordering::Relaxed);
        self.owner.store(0, Ordering::SeqCst);
        if self.waiters.load(Ordering::SeqCst) > 0 {
            self.free.notify_one();
        }
        let was = w.leave_guest();
        g = match timeout {
            Some(t) => wait_for(&self.changed, g, t),
            None => wait(&self.changed, g),
        };
        drop(g);
        if self
            .owner
            .compare_exchange(0, me, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            self.acquire(me, w);
        }
        self.depth.store(depth, Ordering::Relaxed);
        self.holder
            .store(GAME_ID.with(Cell::get), Ordering::Relaxed);
        self.holder_call.store(call, Ordering::Relaxed);
        self.holder_site.store(site, Ordering::Relaxed);
        if was {
            w.enter_guest();
        }
    }
}

/// What [`KernelLock::release_all`] gave back: the thread's holds (0: it held none) and the platform function and
/// port code site its hold was named by, which [`KernelLock::take_again`] restores.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Holds {
    depth: u32,
    call: u32,
    site: usize,
}

/// A critical section's owner (a thread id, 0 when free) and its count of holds.
#[derive(Default, Clone, Copy)]
struct Section {
    owner: u32,
    count: u32,
}

/// An engine moved to the OS thread that runs it (or kept as the template).
struct SendEngine(Box<Engine>);

// SAFETY: a thread's engine is used by the one OS thread it is moved to; what it shares with other
// engines (memory, the kernel table, the template's tables) is reached under the locks the module
// documentation names. Its `Rc`s (test doubles, the open handler) are not copied into it
// (`Engine::thread_context`).
unsafe impl Send for SendEngine {}

/// What the real threads of one run share.
pub struct World {
    /// The run this world is (`crate::units::platform::KernelRef::id`): the key of the hitch log's run-wide records
    /// (a test process runs several at once).
    run: usize,
    kernel: KernelLock,
    /// The device lock: the Direct3D 9 platform functions' own ([`device_call`], the layer's
    /// `device_calls`), so the thousands of device calls a frame do not take the kernel lock.
    /// Taken inside the kernel lock where both are held (a kernel-locked function that reaches the
    /// device's state: [`device_guard`]), never the other way round.
    device: KernelLock,
    /// Critical sections not 4-aligned (a fallback): their owners and holds. Aligned ones keep
    /// theirs in their own guest words ([`section_words`]).
    sections: Mutex<AddrMap<u32, Section>>,
    /// The threads parked waiting for a critical section, each with its section's address.
    section_parkers: Mutex<Vec<std::sync::Arc<Waiter>>>,
    /// Interlocked operations on words that are not 4-aligned.
    unaligned: Mutex<()>,
    /// Game threads running game code ([`World::enter_guest`]).
    running: AtomicUsize,
    /// A barrier is on: threads stop at their next safe point.
    stop: AtomicBool,
    barrier: Mutex<()>,
    barrier_moved: Condvar,
    /// Functions registered after the start, in order ([`registered`]).
    late: Mutex<Vec<(u32, AbiFn)>>,
    late_count: AtomicUsize,
    /// The import slots and their names (the kernel table's, copied at the start).
    import_names: AddrMap<u32, &'static str>,
    /// The engine new threads' engines are made from.
    template: Mutex<Option<SendEngine>>,
    /// The first stop of a game thread other than main, for main's next frame end.
    stopped: Mutex<Option<String>>,
    /// A game thread that has run has a suspend count above 0 (`SuspendThread`): threads look at
    /// their own at their next platform call, wait or sleep and park there ([`park_if_suspended`]):
    /// each thread's flag by its index in the thread host's list ([`Ctx::suspend`]), set under
    /// the kernel lock ([`suspends_changed`]).
    suspend_flags: Mutex<Vec<(usize, std::sync::Arc<AtomicBool>)>>,
    /// The threads blocked in a wait on kernel objects, each with its objects
    /// ([`World::wait_for_objects`]): a change of an object wakes only its own waiters.
    waiters: Mutex<Vec<std::sync::Arc<Waiter>>>,
    /// How many threads are in [`World::waiters`] (read without its lock: [`sync`]'s releases
    /// look at it before they look for those waiters).
    waiters_n: AtomicUsize,
    /// Events and semaphores by handle, kept off the kernel lock ([`sync`]).
    sync: Mutex<AddrMap<u32, std::sync::Arc<sync::Object>>>,
    /// Moved on when an event or a semaphore is made or closed: each thread's handle cache
    /// ([`Ctx::sync_cache`]) starts again.
    sync_epoch: AtomicU64,
    /// How many times blocked threads woke from waits on objects (all threads, the whole run).
    wakes: AtomicU64,
    /// Of [`World::wakes`], the passes whose park returned without a wake: at the wait's timeout,
    /// or early, as the system may return a park (`std::thread::park_timeout` allows it; Windows'
    /// waits on an address returned early hundreds of times a second while other threads of the
    /// process woke threads on many addresses, measured 2026-11-11). Such a pass looks once and
    /// parks again; it is not a wake.
    unwoken: AtomicU64,
    /// Threads parked by a suspend now, and parks so far ([`park_if_suspended`]).
    parked: AtomicU32,
    parks: AtomicU32,
    /// `SuspendThread` calls so far ([`suspend_called`]).
    suspends: AtomicU32,
    /// [`World::stopped`] holds a stop: the main thread's check before each sleep's end is one
    /// load ([`main_stop_check`]).
    any_stop: AtomicBool,
    /// [`start`] took the kernel lock on the host's thread for the start-up (the C runtime's, the
    /// static initializers, the host's own use of the kernel table); the first frame gives it back
    /// ([`Ctx::frame_begins`]).
    held_from_start: AtomicBool,
    /// Each thread-local storage index's generation: `TlsAlloc` and `TlsFree` move it on, so a
    /// value a thread set before reads 0 ([`Ctx::tls`]).
    tls_gen: Box<[AtomicU32]>,
    /// The same for fiber-local storage (`FlsAlloc`, `FlsFree`), and which indexes are allocated
    /// (`FlsSetValue` answers 0 for one that is not): real threads keep FLS values per thread too
    /// ([`Ctx::fls`]), off the kernel lock.
    fls_gen: Box<[AtomicU32]>,
    fls_in_use: Box<[AtomicBool]>,
    /// `NV_REAL_DUMP` (a diagnostic): every thread's record, for [`dump_threads`].
    dump: Option<Dump>,
    /// Frames main has begun ([`Ctx::frame_begins`]): `NV_HANG_DUMP`'s watchdog ([`watch_for_hangs`]) reads it.
    frames: AtomicU64,
}

impl World {
    fn new(import_names: AddrMap<u32, &'static str>, run: usize) -> Self {
        World {
            run,
            kernel: KernelLock::new(),
            device: KernelLock::device(),
            sections: Mutex::new(AddrMap::default()),
            section_parkers: Mutex::new(Vec::new()),
            unaligned: Mutex::new(()),
            running: AtomicUsize::new(0),
            stop: AtomicBool::new(false),
            barrier: Mutex::new(()),
            barrier_moved: Condvar::new(),
            late: Mutex::new(Vec::new()),
            late_count: AtomicUsize::new(0),
            import_names,
            template: Mutex::new(None),
            stopped: Mutex::new(None),
            suspend_flags: Mutex::new(Vec::new()),
            waiters: Mutex::new(Vec::new()),
            waiters_n: AtomicUsize::new(0),
            sync: Mutex::new(AddrMap::default()),
            sync_epoch: AtomicU64::new(0),
            wakes: AtomicU64::new(0),
            unwoken: AtomicU64::new(0),
            parked: AtomicU32::new(0),
            parks: AtomicU32::new(0),
            suspends: AtomicU32::new(0),
            any_stop: AtomicBool::new(false),
            held_from_start: AtomicBool::new(false),
            tls_gen: (0..TLS_INDEXES).map(|_| AtomicU32::new(0)).collect(),
            fls_gen: (0..FLS_INDEXES).map(|_| AtomicU32::new(0)).collect(),
            fls_in_use: (0..FLS_INDEXES).map(|_| AtomicBool::new(false)).collect(),
            dump: dump_from_env().then(Dump::default),
            frames: AtomicU64::new(0),
        }
    }

    /// This OS thread runs game code from now on (counted for the barrier); waits while a barrier
    /// is on.
    fn enter_guest(&self) {
        loop {
            if self.stop.load(Ordering::SeqCst) {
                let mut g = guard(&self.barrier);
                while self.stop.load(Ordering::SeqCst) {
                    g = wait(&self.barrier_moved, g);
                }
            }
            self.running.fetch_add(1, Ordering::SeqCst);
            if !self.stop.load(Ordering::SeqCst) {
                break;
            }
            self.running.fetch_sub(1, Ordering::SeqCst);
            let _g = guard(&self.barrier);
            self.barrier_moved.notify_all();
        }
        COUNTED.with(|c| c.set(true));
    }

    /// This OS thread stops running game code (a wait, a sleep, its end); answers whether it was
    /// counted (the host's own thread never is).
    fn leave_guest(&self) -> bool {
        release_direct(self);
        // No reference into a shared extension slot is live here: give them back.
        if crate::extend::holds_shared() {
            crate::extend::release_held();
        }
        if !COUNTED.with(|c| c.replace(false)) {
            return false;
        }
        self.running.fetch_sub(1, Ordering::SeqCst);
        if self.stop.load(Ordering::SeqCst) {
            let _g = guard(&self.barrier);
            self.barrier_moved.notify_all();
        }
        true
    }

    /// A point where a game thread may stop for a barrier: platform calls, interlocked
    /// operations, waits and sleeps. One load when no barrier is on.
    #[inline]
    fn safe_point(&self) {
        if crate::extend::holds_shared() {
            crate::extend::release_held();
        }
        if self.stop.load(Ordering::Relaxed) && self.leave_guest() {
            self.enter_guest();
        }
    }

    /// Runs `f` while every game thread is stopped at a safe point or waiting (none running game
    /// code). Called by the host between frames (main is waiting then), holding the kernel lock
    /// (so no thread stopped here holds it).
    pub fn barrier<R>(&self, f: impl FnOnce() -> R) -> R {
        let was = self.leave_guest();
        let mut g = guard(&self.barrier);
        self.stop.store(true, Ordering::SeqCst);
        while self.running.load(Ordering::SeqCst) > 0 {
            g = wait_for(&self.barrier_moved, g, Duration::from_millis(1));
        }
        let r = f();
        self.stop.store(false, Ordering::SeqCst);
        self.barrier_moved.notify_all();
        drop(g);
        if was {
            self.enter_guest();
        }
        r
    }

    /// The engine of a new game thread `id` (index `index` in the thread host's list).
    fn context(&'static self, id: u32, index: usize) -> Engine {
        let template = guard(&self.template);
        let template = &template
            .as_ref()
            .expect("real threads' template (made by `start`)")
            .0;
        let mut ctx = template
            .real
            .as_ref()
            .expect("the template is a real thread's engine")
            .for_thread(id, index);
        ctx.record = self.new_record(id);
        guard(&self.suspend_flags).push((index, std::sync::Arc::clone(&ctx.suspend)));
        let mut e = template.thread_context(ctx);
        e.mem.set_view_thread(id);
        if self.dump.is_some() {
            e.set_call_hook(Some(record_call));
        }
        e
    }

    /// `NV_REAL_DUMP`: a new record for thread `id`, listed for [`dump_threads`].
    fn new_record(&self, id: u32) -> Option<std::sync::Arc<ThreadRecord>> {
        let dump = self.dump.as_ref()?;
        let record = std::sync::Arc::new(ThreadRecord::new(id));
        guard(&dump.records).push(record.clone());
        Some(record)
    }

    /// Whether the platform function at `addr` (not a replaced synchronisation import) runs under
    /// the kernel lock.
    fn locked_addr(&self, addr: u32) -> bool {
        match self.import_names.get(&addr) {
            Some(name) => !SYNC_IMPORTS.contains(name) && !unlocked_import(name),
            // A platform object's code (COM methods, `GetProcAddress` answers). Game addresses are
            // the game's code, even where a platform version stands in (the memory manager, the
            // C runtime's heap: on the heap's own lock).
            None => crate::mem::PLATFORM_AREA.contains(&addr),
        }
    }
}

/// A thread blocked in a wait on kernel objects ([`World::wait_for_objects`]).
struct Waiter {
    thread: std::thread::Thread,
    handles: Vec<u32>,
    /// One of its objects changed since it last looked (set under the kernel lock).
    woken: AtomicBool,
    /// It waits for all of its objects at once (`WaitForMultipleObjects` with `bWaitAll`).
    all: bool,
}

/// How long a blocked wait watches for its signal before the thread parks ([`watch_briefly`]):
/// `NV_WAIT_SPIN_US` microseconds; unset, 50 on a machine with more than 2 logical processors
/// and 0 (park at once) on one with 2 or fewer, where a watching thread would hold up the one
/// that is to signal it. Waking a parked thread costs Windows tens of microseconds, and the game's
/// hand-offs answer within that: its file reads go through one thread (OEI's IO thread,
/// `00aa8430`), a request and a semaphore each way, about 12,000 of them in the Goodsprings load,
/// where those wake-ups were most of the time (measure/stutter/REAL-THREADS.md). A thread waiting
/// for longer pays this much CPU, once, most of it yielding (see [`watch_briefly`]).
fn wait_spin() -> Duration {
    static SPIN: std::sync::OnceLock<Duration> = std::sync::OnceLock::new();
    *SPIN.get_or_init(|| {
        let default = if std::thread::available_parallelism().map_or(1, |n| n.get()) > 2 {
            50
        } else {
            0
        };
        let us = std::env::var("NV_WAIT_SPIN_US")
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(default);
        Duration::from_micros(us)
    })
}

/// How long [`watch_briefly`] spins before it yields its time slice between looks.
const WATCH_SPIN_ONLY: Duration = Duration::from_micros(10);

/// Watches `flag` for [`wait_spin`] (or `timeout`, if shorter): whether it was set meanwhile. The
/// first [`WATCH_SPIN_ONLY`] it only spins; after that it yields between looks (`SwitchToThread`,
/// which returns at once when no other thread is ready to run), so a thread that is to set the
/// flag gets the processor when there is no other.
fn watch_briefly(flag: &AtomicBool, timeout: Option<Duration>) -> bool {
    let limit = timeout.map_or(wait_spin(), |t| t.min(wait_spin()));
    if limit.is_zero() {
        return flag.load(Ordering::Acquire);
    }
    let started = std::time::Instant::now();
    loop {
        for _ in 0..64 {
            if flag.load(Ordering::Acquire) {
                return true;
            }
            std::hint::spin_loop();
        }
        let spent = started.elapsed();
        if spent >= limit {
            return flag.load(Ordering::Acquire);
        }
        if spent >= WATCH_SPIN_ONLY {
            std::thread::yield_now();
        }
    }
}

impl World {
    /// Held by this thread (the kernel lock): gives it back whole, parks until one of `me`'s
    /// objects changes ([`object_signalled`]) or `timeout`, and takes it again. The thread is not
    /// running game code meanwhile. A change made after the flag is cleared here unparks it (it
    /// sets the flag under the lock, then unparks), so none is missed. It watches the flag
    /// briefly before it parks ([`watch_briefly`]); an unpark that finds it watching leaves the
    /// next park a spurious return, which the caller's loop takes as any other.
    fn wait_for_objects(&self, me: &Waiter, timeout: Option<Duration>) {
        me.woken.store(false, Ordering::SeqCst);
        let held = self.kernel.release_all();
        let was = self.leave_guest();
        let watched = std::time::Instant::now();
        let mut parked = false;
        if !me.woken.load(Ordering::SeqCst) && !watch_briefly(&me.woken, timeout) {
            match timeout {
                // What is left of the timeout after the watch.
                Some(t) => {
                    let left = t.saturating_sub(watched.elapsed());
                    if !left.is_zero() {
                        std::thread::park_timeout(left);
                        parked = true;
                    }
                }
                None => {
                    std::thread::park();
                    parked = true;
                }
            }
        }
        let unwoken = parked && !me.woken.load(Ordering::SeqCst);
        if was {
            self.enter_guest();
        }
        self.kernel.take_again(self, held);
        self.count_pass(unwoken);
    }

    /// Counts a pass of a blocked wait ([`World::wakes`]); `unwoken`: its park returned without a
    /// wake ([`World::unwoken`]). The pass is counted first, so a reader that loads `unwoken`
    /// before `wakes` never sees more unwoken passes than passes.
    fn count_pass(&self, unwoken: bool) {
        self.wakes.fetch_add(1, Ordering::SeqCst);
        if unwoken {
            self.unwoken.fetch_add(1, Ordering::SeqCst);
        }
        if let Some(s) = lock_stats() {
            s.wakes[role()].fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Wakes every thread blocked in a wait (a game thread stopped: the main thread ends with it).
    fn wake_all_waiters(&self) {
        for o in guard(&self.waiters)
            .iter()
            .chain(guard(&self.section_parkers).iter())
        {
            o.woken.store(true, Ordering::SeqCst);
            o.thread.unpark();
        }
        for o in guard(&self.sync).values() {
            o.wake_all();
        }
    }
}

/// The object `handle` changed so that waiters on it may go on (under the kernel lock,
/// `thread_host::signal_object`): wakes the threads waiting on it, and only them.
pub(crate) fn object_signalled(e: &Engine, handle: u32) {
    let Some(r) = &e.real else { return };
    for o in guard(&r.world.waiters).iter() {
        if o.handles.contains(&handle) {
            o.woken.store(true, Ordering::SeqCst);
            o.thread.unpark();
        }
    }
}

/// One game thread's own part of real threads (`Engine::real`).
pub struct Ctx {
    /// Its id (`GetCurrentThreadId`) and its index in the thread host's list.
    pub id: u32,
    pub index: usize,
    /// Its last-error code (`GetLastError`), swapped into the kernel table around each locked
    /// platform call.
    pub last_error: u32,
    /// Its thread-local storage values (`TlsGetValue`), by index, each with the index's generation
    /// when it was set ([`World::tls_gen`]): a value from before the index was freed or handed out
    /// again reads 0, as Windows clears an index on every thread.
    tls: Vec<(u32, u32)>,
    /// Its fiber-local storage values (`FlsGetValue`), as [`Ctx::tls`] (each game thread is one
    /// fiber).
    fls: Vec<(u32, u32)>,
    /// `NV_REAL_DUMP`: what this thread is doing, for [`dump_threads`]; `None` otherwise.
    record: Option<std::sync::Arc<ThreadRecord>>,
    /// This thread is suspended (`SuspendThread`) and parks at its next platform call, wait or
    /// sleep ([`World::suspend_flags`]).
    suspend: std::sync::Arc<AtomicBool>,
    /// The platform functions behind the kernel lock, by address: what [`locked_call`] runs.
    locked: Locked,
    /// How many of [`World::late`] this engine has taken.
    late_seen: usize,
    /// Events and semaphores this thread looked up, by handle (`None`: not one), while
    /// [`World::sync_epoch`] is [`Ctx::sync_seen`].
    sync_cache: AddrMap<u32, Option<std::sync::Arc<sync::Object>>>,
    sync_seen: u64,
    world: &'static World,
}

/// The functions behind the kernel and device locks ([`Ctx::locked`]), by address; those in the layer's device
/// ranges (`units::platform::layer_device_calls`) also by their place there, so [`device_call`] (once for every
/// Direct3D call the game makes, about 16,000 a frame in a crowded street) finds its function by an index instead
/// of a hash look-up.
#[derive(Clone, Default)]
struct Locked {
    by_addr: AddrMap<u32, AbiFn>,
    /// By the byte offset into the device ranges, laid end to end ([`device_slot`]).
    device: Vec<Option<AbiFn>>,
}

impl Locked {
    fn insert(&mut self, addr: u32, f: AbiFn) {
        self.insert_in(crate::units::platform::layer_device_calls(), addr, f);
    }

    /// [`Locked::insert`] with `ranges` as the device ranges.
    fn insert_in(&mut self, ranges: &[std::ops::Range<u32>], addr: u32, f: AbiFn) {
        self.by_addr.insert(addr, f);
        if let Some(slot) = device_slot_in(ranges, addr) {
            if self.device.len() <= slot {
                self.device.resize(slot + 1, None);
            }
            self.device[slot] = Some(f);
        }
    }

    fn get(&self, addr: u32) -> Option<AbiFn> {
        self.by_addr.get(&addr).copied()
    }

    /// [`Locked::get`] for a device function: by its slot when it has one, else by address.
    #[inline]
    fn device(&self, addr: u32) -> Option<AbiFn> {
        self.device_in(crate::units::platform::layer_device_calls(), addr)
    }

    /// [`Locked::device`] with `ranges` as the device ranges.
    #[inline]
    fn device_in(&self, ranges: &[std::ops::Range<u32>], addr: u32) -> Option<AbiFn> {
        match device_slot_in(ranges, addr) {
            Some(slot) => self.device.get(slot).copied().flatten(),
            None => self.get(addr),
        }
    }
}

/// `addr`'s byte offset into the layer's device ranges laid end to end, `None` outside them.
#[inline]
fn device_slot(addr: u32) -> Option<usize> {
    device_slot_in(crate::units::platform::layer_device_calls(), addr)
}

/// [`device_slot`] in `ranges`.
#[inline]
fn device_slot_in(ranges: &[std::ops::Range<u32>], addr: u32) -> Option<usize> {
    let mut base = 0usize;
    for r in ranges {
        if r.contains(&addr) {
            return Some(base + (addr - r.start) as usize);
        }
        base += r.len();
    }
    None
}

impl Ctx {
    /// A context like this one for game thread `id` at `index`: no TLS values, no last error.
    fn for_thread(&self, id: u32, index: usize) -> Ctx {
        Ctx {
            id,
            index,
            last_error: 0,
            tls: Vec::new(),
            fls: Vec::new(),
            record: None,
            suspend: std::sync::Arc::new(AtomicBool::new(false)),
            locked: self.locked.clone(),
            late_seen: self.late_seen,
            sync_cache: AddrMap::default(),
            sync_seen: u64::MAX,
            world: self.world,
        }
    }

    /// An object's state changed (under the kernel lock): its waiters look again when it is
    /// released (`thread_host::signal`).
    pub(crate) fn changed(&self) {
        // Only the holder sets the flag, which is what lets the release read it plainly.
        debug_assert!(
            self.world.kernel.held_here(),
            "an object changed without the kernel lock"
        );
        self.world.kernel.dirty.store(true, Ordering::Relaxed);
    }

    /// The main thread starts running game code (`true`, counted for the barrier) or ends.
    pub(crate) fn main_runs(&self, runs: bool) {
        if runs {
            self.world.enter_guest();
        } else {
            self.world.leave_guest();
        }
    }

    /// The main thread at its frame's end: gives the kernel lock back whole and stops running game
    /// code (`thread_host::end_main_frame`). Answers the holds to take again.
    pub(crate) fn release_kernel(&self) -> Holds {
        let depth = self.world.kernel.release_all();
        self.world.leave_guest();
        depth
    }

    /// The main thread at its next frame: runs game code again and takes the kernel lock with
    /// `depth` holds ([`Ctx::release_kernel`]).
    pub(crate) fn take_kernel(&self, depth: Holds) {
        self.world.enter_guest();
        self.world.kernel.take_again(self.world, depth);
    }

    /// The host hands a frame to main (`thread_host::begin_main_frame`): the kernel lock it took
    /// at the last frame's end goes back.
    pub(crate) fn frame_begins(&self, host_holds: bool) {
        self.world.frames.fetch_add(1, Ordering::Relaxed);
        if let Some(s) = lock_stats() {
            s.frame_begins();
        }
        if host_holds {
            self.world.kernel.unlock();
        }
        // The hold [`start`] took for the start-up before the first frame.
        if self.world.held_from_start.swap(false, Ordering::SeqCst) {
            self.world.kernel.unlock();
        }
    }

    /// Main's frame ended (`thread_host::finish_main_frame`, on the host's thread): the host takes
    /// the kernel lock while it has the engine, and hands deferred pages back at a barrier when
    /// enough wait, and the moved families' freed buffers with them
    /// ([`crate::typed::moved::Buffers::reclaim`]: no thread may be inside a buffer access). Answers
    /// a game thread's stop, if one stopped.
    pub(crate) fn frame_ended(
        &self,
        mem: &mut crate::Mem,
        moved: Option<&'static crate::typed::moved::Moved>,
        clock_us: u64,
    ) -> Option<String> {
        let w = self.world;
        w.kernel.lock(w);
        if let Some(s) = lock_stats() {
            s.frame_ended(clock_us);
        }
        let buffers =
            moved.filter(|m| m.buffers.retired_bytes() >= crate::typed::moved::RECLAIM_AT);
        if mem.deferred_pages() >= HAND_BACK_AT || buffers.is_some() {
            let started =
                (lock_stats().is_some() || crate::hitch::on()).then(std::time::Instant::now);
            w.barrier(|| {
                mem.hand_back_deferred();
                if let Some(m) = buffers {
                    m.buffers.reclaim();
                }
            });
            if let Some(t) = started {
                let d = t.elapsed();
                if let Some(s) = lock_stats() {
                    s.barrier.add(d);
                }
                // The hitch log: the hand-back at the frame's end, with every game thread stopped.
                crate::hitch::add(
                    crate::hitch::Count::HandBackNs,
                    d.as_nanos().min(u128::from(u64::MAX)) as u64,
                );
            }
        }
        guard(&w.stopped).clone()
    }
}

/// Runs `f`, a wait outside the platform layer (a shared extension slot another thread holds,
/// `extend::hold`), as a thread that runs no game code meanwhile, so a barrier does not wait for
/// it; with stepped threads (`real` none) it just runs `f`.
pub(crate) fn blocking<R>(real: Option<&Ctx>, f: impl FnOnce() -> R) -> R {
    match real {
        Some(c) => {
            let was = c.world.leave_guest();
            let r = f();
            if was {
                c.world.enter_guest();
            }
            r
        }
        None => f(),
    }
}

/// Turns real threads on for `e`, before the game makes its threads (the host, before the
/// game's `main`): its memory becomes shared, the synchronisation imports become real ones, the
/// other platform functions go behind the kernel lock, and `e` becomes the main thread's engine.
/// Refused (stepped threads stay) while a diagnostic is on, or once a game thread ran stepped; a
/// thread made earlier that has not run yet starts here, on its own OS thread (one made suspended
/// starts when resumed).
///
/// Returns holding the kernel lock on the calling (host's) thread: the start-up before the first
/// frame (the C runtime's, the static initializers, the host's own use of the kernel table) runs
/// with it, and game threads made then wait for it at their first platform call. The first
/// `Ctx::frame_begins` (`thread_host::begin_main_frame`) gives it back. A caller that runs no frames
/// (a test) keeps it: game threads then take it only while the caller waits or sleeps.
pub fn start(e: &mut Engine) -> Result<(), String> {
    if e.real.is_some() {
        return Ok(());
    }
    if let Some(why) = diagnostic_on(e) {
        return Err(format!(
            "NV_THREADS=real: {why} needs stepped threads (they run stepped)"
        ));
    }
    crate::thread_host::ensure_main(e);
    if let Some(t) = e.kernel.threads.list[1..]
        .iter()
        .find(|t| t.state != crate::thread_host::RunState::NotStarted)
    {
        return Err(format!(
            "NV_THREADS=real: game thread {} (start {:08x}) ran stepped already (they run stepped)",
            t.id, t.start
        ));
    }
    // No time slices and no wakes: the threads run beside each other.
    e.slice_hook = None;
    e.slice_len = 0;
    e.slice_left = 0;
    e.kernel.threads.wake_pending = false;
    e.kernel.threads.overrun = false;
    // The kernel table, the device state, the memory and the world below live for good: game
    // threads may still use them after the main engine is gone.
    e.kernel.leak();
    e.device.leak();
    // The compact culling copy's store track (`engine_typed::culling::compact`, NV_CULL_COMPACT on
    // or check) is made before the memory is shared, so every view carries it.
    if std::env::var("NV_CULL_COMPACT").is_ok_and(|v| v == "on" || v == "check") {
        let _ = e.mem.enable_track();
    }
    e.mem.start_sharing();
    let world: &'static World = Box::leak(Box::new(World::new(
        e.kernel.import_names.clone(),
        e.kernel.id(),
    )));
    // The events and semaphores made before (the C runtime's start-up, static initializers): kept
    // off the kernel lock from here as the ones made after ([`sync`]).
    let real_sync = sync::wanted();
    if real_sync {
        sync::adopt(world, e);
    }
    let mut locked = Locked::default();
    let mut addrs = e.registered_addrs();
    addrs.sort_unstable();
    for addr in addrs {
        if let Some(name) = world.import_names.get(&addr) {
            if let Some(f) = sync_import(name) {
                e.register_here(addr, f);
                continue;
            }
            // Events and semaphores off the kernel lock; their platform functions stay behind it
            // for the handles that are not ones ([`sync`]).
            if let Some(f) = sync::import(name).filter(|_| real_sync) {
                if let Some(original) = e.registered_fn(addr) {
                    locked.insert(addr, original);
                }
                e.register_here(addr, f);
                continue;
            }
        }
        if let Some(f) = real_fls(addr) {
            e.register_here(addr, f);
            continue;
        }
        if world.locked_addr(addr) {
            if let Some(f) = e.registered_fn(addr) {
                locked.insert(addr, f);
                e.register_here(addr, locked_call);
            }
        }
    }
    let tls = crate::units::platform::tls_values_of(e, MAIN_THREAD_ID)
        .into_iter()
        .map(|v| (v, 0))
        .collect();
    e.real = Some(Box::new(Ctx {
        id: MAIN_THREAD_ID,
        index: 0,
        last_error: e.kernel.last_error,
        tls,
        fls: Vec::new(),
        record: world.new_record(MAIN_THREAD_ID),
        suspend: std::sync::Arc::new(AtomicBool::new(false)),
        locked,
        late_seen: 0,
        sync_cache: AddrMap::default(),
        sync_seen: u64::MAX,
        world,
    }));
    e.mem.set_view_thread(MAIN_THREAD_ID);
    if world.dump.is_some() {
        e.set_call_hook(Some(record_call));
    }
    let template = {
        let ctx = e.real.as_ref().map(|r| r.for_thread(0, 0));
        e.thread_context(ctx.expect("the main thread's context"))
    };
    *guard(&world.template) = Some(SendEngine(Box::new(template)));
    // The host keeps the kernel table to itself between frames; from here until the first frame
    // too (threads made at start-up wait for it at their first platform call).
    world.kernel.lock(world);
    world.held_from_start.store(true, Ordering::SeqCst);
    if let Some(secs) = hang_dump_secs() {
        watch_for_hangs(world, secs);
    }
    for i in 1..e.kernel.threads.list.len() {
        if e.kernel.threads.list[i].suspend_count == 0 {
            start_thread(e, i);
        }
    }
    Ok(())
}

/// The diagnostic that keeps real threads off (R6), if one is on.
pub(crate) fn diagnostic_on(e: &Engine) -> Option<&'static str> {
    if crate::profile::on() {
        return Some("the profile (NV_PROFILE)");
    }
    if e.call_trace().is_some() {
        return Some("an nv-trace record (NV_TRACE_OUT)");
    }
    if e.trace().is_some() {
        return Some("the return trace (NV_MOVE_TRACE)");
    }
    if e.call_log.is_some()
        || e.call_budget().is_some()
        || e.call_counts().is_some()
        || e.call_hook().is_some()
        || e.free_hook.is_some()
    {
        return Some("a per-call diagnostic");
    }
    if crate::census::settings().is_some() {
        return Some("the heap census (NV_CENSUS)");
    }
    if e.mem.diagnostics_on() {
        return Some("a memory diagnostic (NV_TOUCH, NV_WATCH, NV_RACE_CENSUS)");
    }
    if e.kernel.threads.order.is_some() {
        return Some("the thread order (NV_MOVE_THREADS)");
    }
    if crate::queue_check::enabled() {
        return Some("the queue check (NV_QUEUE_CHECK)");
    }
    if e.typed_any_dual() {
        return Some("a typed family's dual run (NV_TYPED=<family>:dual)");
    }
    None
}

/// Starts game thread `i` of the thread host's list on its own OS thread (under the kernel lock:
/// `CreateThread`, `ResumeThread`).
pub(crate) fn start_thread(e: &mut Engine, i: usize) {
    let world = e
        .real
        .as_ref()
        .expect("a real thread starts from a real thread's engine")
        .world;
    let t = &mut e.kernel.threads.list[i];
    t.state = RunState::Running;
    let (id, start, parameter) = (t.id, t.start, t.parameter);
    let engine = SendEngine(Box::new(world.context(id, i)));
    std::thread::Builder::new()
        .name(format!("game thread {id}"))
        .stack_size(THREAD_STACK)
        .spawn(move || {
            qos::thread_started();
            run_thread(engine, world, i, start, parameter)
        })
        .expect("a real game thread");
}

/// `ExitThread`'s unwind (no panic message: [`std::panic::resume_unwind`]).
struct ThreadExit(u32);

/// A real game thread's body: `start(parameter)` on its own engine, then its end in the thread
/// host's list.
fn run_thread(engine: SendEngine, world: &'static World, i: usize, start: u32, parameter: u32) {
    let mut e = engine.0;
    GAME_THREAD.with(|g| g.set(true));
    let id = e.real.as_ref().map_or(0, |r| r.id);
    GAME_ID.with(|g| g.set(id));
    crate::thread_cpu::register(world.run, id, start);
    // What was registered since the template was made, replacements included (a call finds only
    // a missing function by itself).
    sync_registered(&mut e);
    world.enter_guest();
    let tls = e.new_tls_block();
    e.swap_tls(tls);
    crate::x87::set_control_word(crate::units::crt::x87_control_word(&mut e));
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        e.call(start, &[parameter]).eax
    }));
    let state = match out {
        Ok(code) => RunState::Finished { code },
        Err(payload) => match payload.downcast::<ThreadExit>() {
            Ok(exit) => RunState::Finished { code: exit.0 },
            Err(payload) => {
                let text = payload
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default();
                let first = text.lines().next().unwrap_or("").to_string();
                let path: Vec<String> = e
                    .call_stack
                    .iter()
                    .rev()
                    .take(6)
                    .map(|a| format!("{a:08x}"))
                    .collect();
                RunState::Stopped(if path.is_empty() {
                    first
                } else {
                    format!("{first} (in {})", path.join(" < "))
                })
            }
        },
    };
    if let RunState::Stopped(why) = &state {
        dump_threads(world, &format!("game thread {id} stopped: {why}"));
    }
    world.leave_guest();
    world.kernel.lock(world);
    if let RunState::Stopped(why) = &state {
        let line = format!("{why} (in game thread {id}, start {start:08x})");
        eprintln!("real threads: {line}");
        guard(&world.stopped).get_or_insert(line);
        world.any_stop.store(true, Ordering::SeqCst);
        // Wake the main thread if it waits for a section this thread held, or on an object.
        world.wake_all_waiters();
    }
    let t = &mut e.kernel.threads.list[i];
    t.state = state;
    let handle = t.handle;
    crate::thread_host::signal(&mut e);
    // Its handle is signalled now: its waiters go on.
    object_signalled(&e, handle);
    world.kernel.unlock();
}

/// The function a call at `addr` reaches on this engine: what is registered there, or, for a function
/// real threads wrapped in a lock, the function behind the wrapper: the kernel lock's ([`locked_call`],
/// what the threads' start wraps) or the device lock's ([`device_call`], what a device function
/// registered after the start gets, as the game's device's are). `None` when nothing plain is
/// registered there. (The layer's test of its own create slots, REVIEW-1303 low 3.)
pub fn registered_behind_lock(e: &Engine, addr: u32) -> Option<AbiFn> {
    let f = e.registered_fn(addr)?;
    if crate::abi::same_fn(f, locked_call) || crate::abi::same_fn(f, device_call) {
        return e.real.as_ref()?.locked.device(addr);
    }
    Some(f)
}

/// A platform function under the kernel lock: the one registered at the called address
/// ([`Ctx::locked`]), with the thread's last-error code in the kernel table while it runs.
fn locked_call(e: &mut Engine, args: &[u32]) -> Ret {
    let addr = *e
        .call_stack
        .last()
        .expect("a platform call is on the call stack");
    let world = e
        .real
        .as_ref()
        .expect("a locked platform call on a real thread's engine")
        .world;
    world.kernel.lock(world);
    let _held = Held(world);
    if world.kernel.depth.load(Ordering::Relaxed) == 1 {
        world.kernel.holder_call.store(addr, Ordering::Relaxed);
    }
    // The platform function this game thread is in, for a section waiter's naming (`thread_cpu::call_of`).
    let _in_call = InCall(crate::thread_cpu::enter_call(addr));
    park_if_suspended(e);
    if world.late_count.load(Ordering::Acquire) != e.real.as_ref().map_or(0, |r| r.late_seen) {
        sync_registered(e);
    }
    let (f, mine) = {
        let r = e.real.as_ref().expect("checked above");
        let f = r
            .locked
            .get(addr)
            .unwrap_or_else(|| panic!("{addr:08x}: no locked platform function"));
        (f, r.last_error)
    };
    e.kernel.last_error = mine;
    let ret = f(e, args);
    let now = e.kernel.last_error;
    if let Some(r) = &mut e.real {
        r.last_error = now;
    }
    ret
}

/// [`locked_call`]'s note of the platform function this thread is in, put back however the call ends.
struct InCall(u32);

impl Drop for InCall {
    fn drop(&mut self) {
        crate::thread_cpu::leave_call(self.0);
    }
}

/// The kernel lock's hold of [`locked_call`], given back however the call ends.
struct Held(&'static World);

impl Drop for Held {
    fn drop(&mut self) {
        self.0.kernel.unlock();
    }
}

/// Whether the platform function at `addr` runs under the device lock ([`device_call`]): one of
/// the layer's `device_calls`.
fn device_addr(addr: u32) -> bool {
    device_slot(addr).is_some()
}

/// A platform function of the Direct3D 9 device or one of its objects: under the device lock,
/// not the kernel lock. Their state (the device model and its forwarding, engine-platform's
/// `d3d9::DeviceState` behind `Engine::device`, apart from the kernel) is reached only under it:
/// by these functions, and by the kernel-locked ones that reach it through [`device_guard`]. They
/// touch no kernel object and no last-error code, and never make a reference to the kernel. A
/// suspended thread (`SuspendThread`, the game's task threads at quit) parks here before it takes
/// the device lock, as it does at a kernel-locked call; not while it holds the device lock (a
/// device function calling another), where parking would take the kernel lock inside it.
fn device_call(e: &mut Engine, args: &[u32]) -> Ret {
    let addr = *e
        .call_stack
        .last()
        .expect("a platform call is on the call stack");
    let world = e
        .real
        .as_ref()
        .expect("a device platform call on a real thread's engine")
        .world;
    let _held = device_call_lock(e, world);
    if world.late_count.load(Ordering::Acquire) != e.real.as_ref().map_or(0, |r| r.late_seen) {
        sync_registered(e);
    }
    let f = e
        .real
        .as_ref()
        .expect("checked above")
        .locked
        .device(addr)
        .unwrap_or_else(|| panic!("{addr:08x}: no device platform function"));
    f(e, args)
}

/// A hold of the device lock, given back when dropped ([`device_guard`], [`device_call`]); not
/// `Send`: the lock is the taking thread's, and only it can give it back.
pub struct DeviceGuard(&'static World, std::marker::PhantomData<*const ()>);

impl Drop for DeviceGuard {
    fn drop(&mut self) {
        self.0.device.unlock();
    }
}

/// The device lock for a platform function outside the device's own that reaches the device's
/// state (the windows the device presents in, D3DX's texture calls asking for the real device,
/// NvAPI's check of an `IDirect3D9`), held until the guard drops; `None` without real threads,
/// where one game thread runs at a time. Re-entrant: a device function that calls back into such
/// code takes it again. Take it inside the kernel lock, never the kernel lock inside it.
pub fn device_guard(e: &Engine) -> Option<DeviceGuard> {
    let world = e.real.as_ref()?.world;
    world.device.lock(world);
    Some(DeviceGuard(world, std::marker::PhantomData))
}

/// The device lock for a call that stands in for one of the device's own functions (the native
/// resources' creations, counts, locks, unlocks and descriptions, `native_draw`'s `Resources`),
/// held until the guard drops, taken as [`device_call`] takes it for the function it replaces
/// (REVIEW-1319 low 3): inside a world-draw half the half's hold is taken, or given up when another
/// thread waits for the lock ([`direct_hold`]), and a suspended thread parks before it takes the
/// lock (not while it holds it). So a waiting thread (an IO or loading thread's device call) gets
/// the lock between main's calls as it did at the old slots. `None` without real threads.
pub fn device_call_guard(e: &Engine) -> Option<DeviceGuard> {
    let world = e.real.as_ref()?.world;
    Some(device_call_lock(e, world))
}

/// Runs `f`, pure work inside a kernel-locked platform function that reaches no platform state
/// and no game memory (D3DX's texture translation, on its own copy of the file), with the kernel
/// lock given back meanwhile, so other threads' platform calls go on; then takes it again with
/// the same holds (also if `f` panics, for the platform function's own release). The thread stays
/// counted as running game code, so a barrier waits for it. Not while this thread holds the device
/// lock, which must never wait for the kernel lock: then `f` runs with both held. With stepped
/// threads it just runs `f`.
pub fn without_kernel_lock<R>(e: &Engine, f: impl FnOnce() -> R) -> R {
    released_kernel(e.real.as_ref().map(|r| r.world), f)
}

/// [`without_kernel_lock`] only when this thread holds the kernel lock once (a platform function the game called
/// directly): inside a nested hold (a platform function that runs game code that calls this one) the outer
/// function may be part way through changing platform state, so `f` then runs with the lock held, as before. The
/// kernel table's last-error code is kept across the window ([`keeping_table_last_error`]), so another thread's
/// platform call meanwhile does not leave its code for this thread's caller.
pub fn without_kernel_lock_if_outermost<R>(e: &mut Engine, f: impl FnOnce() -> R) -> R {
    keeping_table_last_error(e, |e| match e.real.as_ref().map(|r| r.world) {
        Some(world)
            if world.kernel.held_here() && world.kernel.depth.load(Ordering::Relaxed) > 1 =>
        {
            f()
        }
        world => released_kernel(world, f),
    })
}

/// Tests: the hold of the kernel lock [`start`] takes for the start-up given back, as the host's first frame does,
/// so this engine's platform calls are outermost ones (depth 1), as main's are in its frames.
#[cfg(any(test, feature = "test-support"))]
pub fn end_start_hold_for_tests(e: &Engine) {
    if e.real.is_some() {
        ctx(e).frame_begins(false);
    }
}

/// Tests: a probe of whether any thread holds the kernel lock of `e`'s run, to ask from another OS thread while `e`'s
/// thread waits inside a platform call (always free without real threads).
#[cfg(any(test, feature = "test-support"))]
pub fn kernel_lock_free_probe(e: &Engine) -> impl Fn() -> bool + Send + 'static {
    let world = e.real.as_ref().map(|r| r.world);
    move || match world {
        Some(w) => w.kernel.owner.load(Ordering::SeqCst) == 0,
        None => true,
    }
}

/// Tests: another OS thread that takes the device lock of `e`'s run once (waiting while another thread holds it) and
/// gives it back; the channel answers once it has it. `None` without real threads.
#[cfg(any(test, feature = "test-support"))]
pub fn device_taker_for_tests(
    e: &Engine,
) -> Option<(std::sync::mpsc::Receiver<()>, std::thread::JoinHandle<()>)> {
    let world = e.real.as_ref()?.world;
    let (tx, rx) = std::sync::mpsc::channel();
    let h = std::thread::spawn(move || {
        world.device.lock(world);
        let _ = tx.send(());
        world.device.unlock();
    });
    Some((rx, h))
}

/// Tests: another OS thread that holds the device lock of `e`'s run until a thread waits for it (at most five
/// seconds), then gives it back; the channel answers once it holds it, the join whether a thread waited meanwhile.
/// `None` without real threads.
#[cfg(any(test, feature = "test-support"))]
pub fn device_holder_for_tests(
    e: &Engine,
) -> Option<(std::sync::mpsc::Receiver<()>, std::thread::JoinHandle<bool>)> {
    let world = e.real.as_ref()?.world;
    let (tx, rx) = std::sync::mpsc::channel();
    let h = std::thread::spawn(move || {
        world.device.lock(world);
        let _ = tx.send(());
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        let mut waited = false;
        while !waited && std::time::Instant::now() < deadline {
            waited = world.device.waiters.load(Ordering::SeqCst) > 0;
            std::thread::yield_now();
        }
        world.device.unlock();
        waited
    });
    Some((rx, h))
}

/// Tests: until a thread waits for the device lock of `e`'s run (false after five seconds, or without real threads).
#[cfg(any(test, feature = "test-support"))]
pub fn device_waited_for_tests(e: &Engine) -> bool {
    let Some(world) = e.real.as_ref().map(|r| r.world) else {
        return false;
    };
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while world.device.waiters.load(Ordering::SeqCst) == 0 {
        if std::time::Instant::now() > deadline {
            return false;
        }
        std::thread::yield_now();
    }
    true
}

/// Tests: how many functions `e`'s run has registered after its start ([`registered`]); 0 without real threads.
#[cfg(any(test, feature = "test-support"))]
pub fn late_registrations_for_tests(e: &Engine) -> usize {
    e.real
        .as_ref()
        .map_or(0, |r| r.world.late_count.load(Ordering::Acquire))
}

/// Tests: `f` registered at `addr` by another game thread's engine, as [`registered`] hands it over (the run's list
/// and count of late registrations), with nothing done on `e`'s thread: `e` takes it at its next look
/// ([`sync_registered`]). Nothing without real threads.
#[cfg(any(test, feature = "test-support"))]
pub fn register_on_another_thread_for_tests(e: &Engine, addr: u32, f: AbiFn) {
    let Some(world) = e.real.as_ref().map(|r| r.world) else {
        return;
    };
    std::thread::spawn(move || {
        let mut late = guard(&world.late);
        late.push((addr, f));
        world.late_count.store(late.len(), Ordering::Release);
    })
    .join()
    .expect("the other thread's registration");
}

/// [`without_kernel_lock_mut`] only when this thread holds the kernel lock once (a platform function the game called
/// directly): inside a nested hold (a platform function that runs game code that calls this one) the outer function
/// may be part way through changing platform state, so `f` then runs with the lock held, as before. For game code a
/// platform function calls back (its own callbacks, as a stream reader's), which runs without the lock anyway when
/// the game calls it itself.
pub fn without_kernel_lock_mut_if_outermost<R>(
    e: &mut Engine,
    f: impl FnOnce(&mut Engine) -> R,
) -> R {
    match e.real.as_ref().map(|r| r.world) {
        Some(world)
            if world.kernel.held_here() && world.kernel.depth.load(Ordering::Relaxed) > 1 =>
        {
            f(e)
        }
        _ => without_kernel_lock_mut(e, f),
    }
}

/// [`without_kernel_lock`] for work that needs the engine itself (game code a platform function calls back, a test
/// that calls a seam's writes from a thread that does not hold the lock), keeping this thread's last-error code across
/// the window ([`keeping_last_error`]).
pub fn without_kernel_lock_mut<R>(e: &mut Engine, f: impl FnOnce(&mut Engine) -> R) -> R {
    keeping_last_error(e, |e| {
        let world = e.real.as_ref().map(|r| r.world);
        released_kernel(world, || f(e))
    })
}

/// Runs `f`, game code a platform function runs with the kernel lock given back, keeping this thread's last-error
/// code. Inside a platform function (this thread holds the lock) the kernel table's last-error code is the working
/// copy of its own (`locked_call` puts it there and keeps it after): it is kept in this thread's context across `f`,
/// where the game code's own platform calls and `GetLastError` find it and change it, and put back in the table after,
/// so a code another thread's platform call left in the table meanwhile is never the one this thread's caller reads.
/// Nothing when this thread does not hold the lock.
fn keeping_last_error<R>(e: &mut Engine, f: impl FnOnce(&mut Engine) -> R) -> R {
    let holds = e.real.as_ref().is_some_and(|r| r.world.kernel.held_here());
    if holds {
        let own = e.kernel.last_error;
        if let Some(r) = &mut e.real {
            r.last_error = own;
        }
    }
    let answer = f(e);
    if holds {
        if let Some(r) = &e.real {
            e.kernel.last_error = r.last_error;
        }
    }
    answer
}

/// Runs `f`, in which this thread gives every hold of the kernel lock back and takes it again with no game code of
/// its own running meanwhile (a wait, a sleep, a park, pure work: D3DX's texture translation), keeping the kernel
/// table's last-error code as this thread had it: read before (only while this thread holds the lock, when the table
/// is its own to read) and written back after, so another thread's platform call made meanwhile does not leave its
/// code for this thread's caller. This thread's context is left alone: game code that holds the lock outside a
/// platform function keeps its code there (`SetLastError`, `GetLastError`), not in the table.
pub fn keeping_table_last_error<R>(e: &mut Engine, f: impl FnOnce(&mut Engine) -> R) -> R {
    let holds = e.real.as_ref().is_some_and(|r| r.world.kernel.held_here());
    let own = holds.then(|| e.kernel.last_error);
    let answer = f(e);
    if let Some(code) = own {
        e.kernel.last_error = code;
    }
    answer
}

/// [`park_here`] keeping the table's last-error code ([`keeping_table_last_error`]): a suspended thread parks with the
/// kernel lock given back. Only a thread the game suspended (at quit) parks; others pass straight through.
fn park_here_keeping(e: &mut Engine) {
    if e.real
        .as_ref()
        .is_some_and(|r| r.suspend.load(Ordering::Relaxed))
    {
        keeping_table_last_error(e, |e| park_here(e));
    }
}

/// [`without_kernel_lock`]'s work on the run's lock world (`None`: stepped threads).
fn released_kernel<R>(world: Option<&'static World>, f: impl FnOnce() -> R) -> R {
    let Some(world) = world else {
        return f();
    };
    // The world draw's hold of the device lock (`NV_DRAW_DIRECT`) given back first, so the kernel lock
    // is released as without it; the next device call takes the hold again.
    release_direct(world);
    if world.device.held_here() || !world.kernel.held_here() {
        return f();
    }
    /// Takes the kernel lock back with the holds given up, however `f` ends.
    struct Retake(&'static World, Holds);
    impl Drop for Retake {
        fn drop(&mut self) {
            self.0.kernel.take_again(self.0, self.1);
        }
    }
    let _retake = Retake(world, world.kernel.release_all());
    f()
}

/// A hold of the kernel lock taken outside a platform call ([`kernel_guard`]), given back when
/// dropped; not `Send`: the lock is the taking thread's.
pub struct KernelGuard(&'static World, std::marker::PhantomData<*const ()>);

impl Drop for KernelGuard {
    fn drop(&mut self) {
        self.0.kernel.unlock();
    }
}

/// The kernel lock for code outside the platform's imports that reaches the platform layer's
/// state (`Kernel::platform`): the mod files seam (`crate::mod_files`), which the extenders'
/// commands call on main, where game code runs without the lock. Held until the guard drops;
/// `None` without real threads, where one game thread runs at a time. Re-entrant. Never hold it
/// across a call into game code, and never take it inside the device lock.
#[track_caller]
pub fn kernel_guard(e: &Engine) -> Option<KernelGuard> {
    let world = e.real.as_ref()?.world;
    world.kernel.lock(world);
    if world.kernel.depth.load(Ordering::Relaxed) == 1 {
        let at: &'static std::panic::Location<'static> = std::panic::Location::caller();
        world.kernel.holder_site.store(
            at as *const std::panic::Location<'static> as usize,
            Ordering::Relaxed,
        );
    }
    Some(KernelGuard(world, std::marker::PhantomData))
}

/// Whether this thread may reach the platform layer's state: it holds the kernel lock, or there
/// are no real threads. For tests and debug assertions.
pub fn kernel_lock_held(e: &Engine) -> bool {
    e.real.as_ref().map_or(true, |r| r.world.kernel.held_here())
}

/// Whether this thread may reach the device's state: it holds the device lock, or there are no
/// real threads (one game thread runs at a time). For debug assertions in the platform layer.
pub fn device_lock_held(e: &Engine) -> bool {
    e.real.as_ref().map_or(true, |r| r.world.device.held_here())
}

/// `f` registered at `addr` on `e`, as real threads keep it: behind the kernel lock when it is a
/// platform function there.
fn install(e: &mut Engine, addr: u32, f: AbiFn) {
    if let (Some(real), true) = (real_fls(addr), e.real.is_some()) {
        e.register_here(addr, real);
        return;
    }
    let Some(r) = &mut e.real else { return };
    if r.world.locked_addr(addr) {
        r.locked.insert(addr, f);
        let wrapper = if device_addr(addr) {
            device_call
        } else {
            locked_call
        };
        e.register_here(addr, wrapper);
    } else {
        e.register_here(addr, f);
    }
}

/// `Engine::register` on a real thread's engine: kept there (under the kernel lock when it is a
/// platform function) and handed to every other engine ([`sync_registered`]).
pub(crate) fn registered(e: &mut Engine, addr: u32, f: AbiFn) {
    sync_registered(e);
    install(e, addr, f);
    let Some(r) = &mut e.real else { return };
    let mut late = guard(&r.world.late);
    late.push((addr, f));
    r.late_seen = late.len();
    r.world.late_count.store(late.len(), Ordering::Release);
    drop(late);
    native_look_again();
}

/// Takes the functions other engines registered since this one last looked; answers whether
/// there were any.
pub(crate) fn sync_registered(e: &mut Engine) -> bool {
    let Some(r) = &mut e.real else { return false };
    let new: Vec<(u32, AbiFn)> = {
        let late = guard(&r.world.late);
        let new = late[r.late_seen.min(late.len())..].to_vec();
        r.late_seen = late.len();
        new
    };
    let any = !new.is_empty();
    for (addr, f) in new {
        install(e, addr, f);
    }
    // Only a registration changes what the device entry's look found (the slots' functions).
    if any {
        native_look_again();
    }
    any
}

/// The real versions of the synchronisation imports the typed code calls most
/// ([`crate::sync_direct`]): each as registered at its slot (the words form, [`sync_import`]) and as
/// itself. One value each, so a direct call can tell that the slot still holds this registration.
#[allow(clippy::type_complexity)]
pub(crate) struct SyncFns {
    pub(crate) interlocked_increment: (AbiFn, fn(&mut Engine, Ptr) -> i32),
    pub(crate) interlocked_decrement: (AbiFn, fn(&mut Engine, Ptr) -> i32),
    pub(crate) interlocked_compare_exchange: (AbiFn, fn(&mut Engine, Ptr, i32, i32) -> i32),
    pub(crate) tls_get_value: (AbiFn, fn(&mut Engine, u32) -> u32),
    pub(crate) tls_set_value: (AbiFn, fn(&mut Engine, u32, u32) -> i32),
    pub(crate) get_current_thread_id: (AbiFn, fn(&mut Engine) -> u32),
    pub(crate) enter_critical_section: (AbiFn, fn(&mut Engine, Ptr)),
    pub(crate) leave_critical_section: (AbiFn, fn(&mut Engine, Ptr)),
}

/// [`SyncFns`]: what [`sync_import`] registers for those eight imports.
pub(crate) static SYNC: SyncFns = SyncFns {
    interlocked_increment: (
        crate::entry!(0, interlocked_increment(Ptr) -> i32).1,
        interlocked_increment,
    ),
    interlocked_decrement: (
        crate::entry!(0, interlocked_decrement(Ptr) -> i32).1,
        interlocked_decrement,
    ),
    interlocked_compare_exchange: (
        crate::entry!(0, interlocked_compare_exchange(Ptr, i32, i32) -> i32).1,
        interlocked_compare_exchange,
    ),
    tls_get_value: (crate::entry!(0, tls_get_value(u32) -> u32).1, tls_get_value),
    tls_set_value: (
        crate::entry!(0, tls_set_value(u32, u32) -> i32).1,
        tls_set_value,
    ),
    get_current_thread_id: (
        crate::entry!(0, get_current_thread_id() -> u32).1,
        get_current_thread_id,
    ),
    enter_critical_section: (
        crate::entry!(0, enter_critical_section(Ptr)).1,
        enter_critical_section,
    ),
    leave_critical_section: (
        crate::entry!(0, leave_critical_section(Ptr)).1,
        leave_critical_section,
    ),
};

/// The real version of a synchronisation import, by name.
fn sync_import(name: &str) -> Option<AbiFn> {
    Some(match name {
        "InterlockedIncrement" => SYNC.interlocked_increment.0,
        "InterlockedDecrement" => SYNC.interlocked_decrement.0,
        "InterlockedExchange" => crate::entry!(0, interlocked_exchange(Ptr, i32) -> i32).1,
        "InterlockedExchangeAdd" => crate::entry!(0, interlocked_exchange_add(Ptr, i32) -> i32).1,
        "InterlockedCompareExchange" => SYNC.interlocked_compare_exchange.0,
        "TlsGetValue" => SYNC.tls_get_value.0,
        "TlsSetValue" => SYNC.tls_set_value.0,
        "GetCurrentThreadId" => SYNC.get_current_thread_id.0,
        "GetLastError" => crate::entry!(0, get_last_error() -> u32).1,
        "SetLastError" => crate::entry!(0, set_last_error(u32)).1,
        "EnterCriticalSection" => SYNC.enter_critical_section.0,
        "LeaveCriticalSection" => SYNC.leave_critical_section.0,
        "TryEnterCriticalSection" => crate::entry!(0, try_enter_critical_section(Ptr) -> i32).1,
        "InitializeCriticalSection" => crate::entry!(0, initialize_critical_section(Ptr)).1,
        "DeleteCriticalSection" => crate::entry!(0, delete_critical_section(Ptr)).1,
        "InitializeCriticalSectionAndSpinCount" => {
            crate::entry!(0, initialize_critical_section_and_spin_count(Ptr, u32) -> i32).1
        }
        "Sleep" => crate::entry!(0, sleep(u32)).1,
        _ => return None,
    })
}

fn ctx(e: &Engine) -> &Ctx {
    e.real
        .as_deref()
        .expect("a real synchronisation import on a real thread's engine")
}

fn ctx_mut(e: &mut Engine) -> &mut Ctx {
    e.real
        .as_deref_mut()
        .expect("a real synchronisation import on a real thread's engine")
}

/// An interlocked operation on the word at `a`: `op` on the atomic word when it is 4-aligned and
/// mapped, else `plain` on the word under the lock for words that are not (the access faults as
/// any does when unmapped). A safe point. Answers the word's old value.
fn interlocked(
    e: &Engine,
    a: u32,
    op: impl FnOnce(&AtomicU32) -> u32,
    plain: impl FnOnce(u32) -> Option<u32>,
) -> u32 {
    let w = ctx(e).world;
    w.safe_point();
    park_here(e);
    if let Some(word) = e.mem.atomic_u32(a) {
        return op(word);
    }
    let _g = guard(&w.unaligned);
    let old = e.mem.u32(a);
    if let Some(new) = plain(old) {
        e.mem.set_u32(a, new);
    }
    old
}

// Real threads: replaces KERNEL32.DLL InterlockedIncrement (import)
fn interlocked_increment(e: &mut Engine, target: Ptr) -> i32 {
    let old = interlocked(
        e,
        target.addr(),
        |w| w.fetch_add(1, Ordering::SeqCst),
        |v| Some(v.wrapping_add(1)),
    );
    old.wrapping_add(1) as i32
}

// Real threads: replaces KERNEL32.DLL InterlockedDecrement (import)
fn interlocked_decrement(e: &mut Engine, target: Ptr) -> i32 {
    let old = interlocked(
        e,
        target.addr(),
        |w| w.fetch_sub(1, Ordering::SeqCst),
        |v| Some(v.wrapping_sub(1)),
    );
    old.wrapping_sub(1) as i32
}

// Real threads: replaces KERNEL32.DLL InterlockedExchange (import)
fn interlocked_exchange(e: &mut Engine, target: Ptr, value: i32) -> i32 {
    let value = value as u32;
    interlocked(
        e,
        target.addr(),
        |w| w.swap(value, Ordering::SeqCst),
        |_| Some(value),
    ) as i32
}

// Real threads: replaces KERNEL32.DLL InterlockedExchangeAdd (import)
fn interlocked_exchange_add(e: &mut Engine, target: Ptr, value: i32) -> i32 {
    let value = value as u32;
    interlocked(
        e,
        target.addr(),
        |w| w.fetch_add(value, Ordering::SeqCst),
        |v| Some(v.wrapping_add(value)),
    ) as i32
}

// Real threads: replaces KERNEL32.DLL InterlockedCompareExchange (import)
fn interlocked_compare_exchange(e: &mut Engine, target: Ptr, exchange: i32, comparand: i32) -> i32 {
    let (exchange, comparand) = (exchange as u32, comparand as u32);
    interlocked(
        e,
        target.addr(),
        |w| match w.compare_exchange(comparand, exchange, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(old) | Err(old) => old,
        },
        |v| (v == comparand).then_some(exchange),
    ) as i32
}

/// `TLS_MINIMUM_AVAILABLE` plus the expansion slots, as `units/platform.rs` has them.
const TLS_INDEXES: usize = 1088;

// Real threads: replaces KERNEL32.DLL TlsGetValue (import)
fn tls_get_value(e: &mut Engine, index: u32) -> u32 {
    let r = ctx(e);
    match r.tls.get(index as usize) {
        Some(&(value, generation)) if value != 0 => {
            if r.world.tls_gen[index as usize].load(Ordering::Acquire) == generation {
                value
            } else {
                stale_tls(e, index, value);
                0
            }
        }
        _ => 0,
    }
}

// Real threads: replaces KERNEL32.DLL TlsSetValue (import)
fn tls_set_value(e: &mut Engine, index: u32, value: u32) -> i32 {
    if index as usize >= TLS_INDEXES {
        return 0;
    }
    let r = ctx_mut(e);
    let generation = r.world.tls_gen[index as usize].load(Ordering::Acquire);
    if r.tls.len() <= index as usize {
        r.tls.resize(index as usize + 1, (0, 0));
    }
    r.tls[index as usize] = (value, generation);
    1
}

/// Fiber-local storage indexes (`units/platform/loader.rs`).
const FLS_INDEXES: usize = crate::units::platform::loader::FLS_INDEX_COUNT;

/// The real version of `FlsGetValue` or `FlsSetValue` at `addr` (the code addresses
/// `GetProcAddress` gives them), if it is one of them: answered from the calling thread's own
/// values, off the kernel lock, as TLS is. (The C runtime reads its per-thread data through
/// `FlsGetValue` on every thread; under the kernel lock that was a large part of the game threads'
/// waits for it.)
fn real_fls(addr: u32) -> Option<AbiFn> {
    use crate::units::platform::loader::{FLS_GET_VALUE, FLS_SET_VALUE};
    match addr {
        FLS_GET_VALUE => Some(crate::entry!(0, fls_get_value(u32) -> u32).1),
        FLS_SET_VALUE => Some(crate::entry!(0, fls_set_value(u32, u32) -> i32).1),
        _ => None,
    }
}

/// `FlsAlloc` (`in_use`) or `FlsFree` of `index` (the platform's, under the kernel lock): with
/// real threads the index's value on every thread reads 0 from now on, and `FlsSetValue` takes
/// it only while allocated (as Windows, and the stepped host's table).
pub(crate) fn fls_index_changed(e: &Engine, index: u32, in_use: bool) {
    if let Some(r) = &e.real {
        let w = r.world;
        if let (Some(g), Some(u)) = (
            w.fls_gen.get(index as usize),
            w.fls_in_use.get(index as usize),
        ) {
            g.fetch_add(1, Ordering::AcqRel);
            u.store(in_use, Ordering::Release);
        }
    }
}

// Real threads: replaces KERNEL32.DLL FlsGetValue (found by name)
fn fls_get_value(e: &mut Engine, index: u32) -> u32 {
    let r = ctx(e);
    match (
        r.fls.get(index as usize),
        r.world.fls_gen.get(index as usize),
    ) {
        (Some(&(value, generation)), Some(g)) if g.load(Ordering::Acquire) == generation => value,
        _ => 0,
    }
}

// Real threads: replaces KERNEL32.DLL FlsSetValue (found by name)
fn fls_set_value(e: &mut Engine, index: u32, value: u32) -> i32 {
    let r = ctx_mut(e);
    let Some(generation) = r
        .world
        .fls_in_use
        .get(index as usize)
        .filter(|u| u.load(Ordering::Acquire))
        .map(|_| r.world.fls_gen[index as usize].load(Ordering::Acquire))
    else {
        return 0;
    };
    if r.fls.len() <= index as usize {
        r.fls.resize(index as usize + 1, (0, 0));
    }
    r.fls[index as usize] = (value, generation);
    1
}

// Real threads: replaces KERNEL32.DLL GetCurrentThreadId (import)

fn get_current_thread_id(e: &mut Engine) -> u32 {
    ctx(e).id
}

// Real threads: replaces KERNEL32.DLL GetLastError (import)
fn get_last_error(e: &mut Engine) -> u32 {
    ctx(e).last_error
}

// Real threads: replaces KERNEL32.DLL SetLastError (import)
fn set_last_error(e: &mut Engine, code: u32) {
    ctx_mut(e).last_error = code;
}

/// The spin count a section uses at most before it parks ([`enter_critical_section`]).
const SECTION_SPIN_MAX: u32 = 4000;

/// A critical section's own words in its guest `RTL_CRITICAL_SECTION`, as Windows keeps them there:
/// the owner (`OwningThread`, +0xc: a thread id, 0 when free) and the threads waiting for it
/// (+4, where Windows keeps its `LockCount`), as atomics; the holds (`RecursionCount`, +8) and the
/// spin count (`SpinCount`, +0x14) are plain words only the owner (or the initialiser) writes.
/// `None` for a section not 4-aligned (the shared table then keeps it: [`World::sections`]).
fn section_words(e: &Engine, a: u32) -> Option<(&AtomicU32, &AtomicU32)> {
    Some((
        e.mem.atomic_u32(a.wrapping_add(0xc))?,
        e.mem.atomic_u32(a.wrapping_add(4))?,
    ))
}

/// Tries to make `me` the owner of a free section: one compare-exchange on its owner word.
fn take_section(owner: &AtomicU32, me: u32) -> bool {
    owner.load(Ordering::Relaxed) == 0
        && owner
            .compare_exchange(0, me, Ordering::Acquire, Ordering::Relaxed)
            .is_ok()
}

// Real threads: replaces KERNEL32.DLL EnterCriticalSection (import)
/// Takes the section for the calling thread (again, counted, when it holds it), as Windows does:
/// one compare-exchange on the section's own owner word when it is free (no shared lock), else
/// its spin count of tries, then the thread parks until the owner's leave wakes it. The kernel
/// lock, if this thread holds it, is given back while it waits.
fn enter_critical_section(e: &mut Engine, section: Ptr) {
    let r = ctx(e);
    let (w, me) = (r.world, r.id);
    w.safe_point();
    park_here_keeping(e);
    let a = section.addr();
    let Some((owner, waiting)) = section_words(e, a) else {
        return enter_section_in_table(e, section);
    };
    let count_at = a.wrapping_add(8);
    if owner.load(Ordering::Relaxed) == me {
        e.mem.set_u32(count_at, e.mem.u32(count_at).wrapping_add(1));
        return;
    }
    if take_section(owner, me) {
        e.mem.set_u32(count_at, 1);
        return;
    }
    // The spin count's low 24 bits, capped; Windows' dynamic-spin flag (`0x02000000`, which
    // `DEFAULT_SECTION_SPIN` carries) is not followed: Windows tunes the count from how often
    // spinning paid off, in ntdll code that is not the game's and not documented, so the count it
    // starts with is kept. No spin while this thread holds the kernel lock (inside a platform
    // call): it would hold up every other thread's platform calls meanwhile, so it parks at once,
    // giving the lock back.
    let spins = if w.kernel.held_here() {
        0
    } else {
        (e.mem.u32(a.wrapping_add(0x14)) & 0x00ff_ffff).min(SECTION_SPIN_MAX)
    };
    for _ in 0..spins {
        std::hint::spin_loop();
        if take_section(owner, me) {
            e.mem.set_u32(count_at, 1);
            return;
        }
    }
    note_state(e, || {
        format!(
            "waiting for critical section {a:08x} (held by thread {})",
            owner.load(Ordering::Relaxed)
        )
    });
    // The kernel table's last-error code as this thread has it while it holds the lock, written back once the lock is
    // taken again, as [`keeping_table_last_error`] does (the wait and a park meanwhile run no game code of its own).
    let own_error = w.kernel.held_here().then(|| e.kernel.last_error);
    let held = w.kernel.release_all();
    let was = w.leave_guest();
    let started = timed_wait().then(std::time::Instant::now);
    let site = if started.is_some() { wait_site(e) } else { 0 };
    // Main's wait: the owner then, the platform function it is in and its processor time, for the hitch log.
    let owned_by = (started.is_some() && role() == 0 && crate::hitch::on()).then(|| {
        let thread = owner.load(Ordering::Relaxed);
        (
            thread,
            crate::thread_cpu::call_of(w.run, thread),
            crate::thread_cpu::cpu_ns(w.run, thread),
            crate::thread_cpu::render_wait_of(w.run, thread),
        )
    });
    // Counted, then listed, then the owner word tried: a leave that frees it after the count sees
    // the count and wakes the listed (`leave_critical_section`), so no wake is missed.
    waiting.fetch_add(1, Ordering::SeqCst);
    let parker = std::sync::Arc::new(Waiter {
        thread: std::thread::current(),
        handles: vec![a],
        woken: AtomicBool::new(false),
        all: false,
    });
    guard(&w.section_parkers).push(std::sync::Arc::clone(&parker));
    // The main thread ends the run when a game thread stopped (it may have stopped holding this
    // section, which then never comes free): the stop wakes the section's waiters.
    let mut stop = None;
    let mut woken = false;
    loop {
        if ctx(e).suspend.load(Ordering::Relaxed) {
            // Suspended meanwhile: it parks without taking the section.
            park_here(e);
        }
        parker.woken.store(false, Ordering::SeqCst);
        // Ordered before the owner word's load below (a Relaxed load may otherwise be read
        // before the store): a leave that read `woken` as still set, and so woke another
        // waiter, freed the section before this fence, and the load sees it free.
        std::sync::atomic::fence(Ordering::SeqCst);
        if take_section(owner, me) {
            break;
        }
        if woken {
            if let Some(stats) = lock_stats() {
                stats.spurious.fetch_add(1, Ordering::Relaxed);
            }
        }
        woken = true;
        if me == MAIN_THREAD_ID && w.any_stop.load(Ordering::SeqCst) {
            stop = guard(&w.stopped).clone();
            break;
        }
        if !parker.woken.load(Ordering::SeqCst) {
            std::thread::park();
        }
    }
    waiting.fetch_sub(1, Ordering::SeqCst);
    guard(&w.section_parkers).retain(|o| !std::sync::Arc::ptr_eq(o, &parker));
    if stop.is_none() {
        e.mem.set_u32(count_at, 1);
    }
    if let Some(t) = started {
        let d = t.elapsed();
        if let Some(stats) = lock_stats() {
            stats.section[role()].add(d);
        }
        hitch_wait(crate::hitch::WaitKind::Section, site, d);
        if let Some((thread, call, cpu_before, render_wait)) = owned_by {
            let ns = d.as_nanos().min(u128::from(u64::MAX)) as u64;
            if ns >= crate::hitch::HOLDER_WAIT_NS {
                crate::hitch::section_holder(
                    w.run,
                    crate::hitch::LockHolder {
                        section: a,
                        thread,
                        start: crate::thread_cpu::start_of(w.run, thread),
                        call,
                        call_name: call_words(w, call),
                        wait_ns: ns,
                        measured_ns: ns,
                        cpu_ns: cpu_before
                            .zip(crate::thread_cpu::cpu_ns(w.run, thread))
                            .map(|(b, after)| after.saturating_sub(b)),
                        site: String::new(),
                        handoffs: 0,
                        render_wait,
                    },
                );
            }
        }
    }
    if was {
        w.enter_guest();
    }
    w.kernel.take_again(w, held);
    if let Some(code) = own_error {
        e.kernel.last_error = code;
    }
    note_state(e, String::new);
    if let Some(why) = stop {
        panic!("{why}");
    }
}

// Real threads: replaces KERNEL32.DLL LeaveCriticalSection (import)
/// Counts a hold down (as on Windows and the stepped host, whoever calls it); at 0 the section is
/// free, and one thread waiting for it wakes to try for it again, as Windows wakes one: the first
/// not woken already (one woken that has not tried yet will try anyway). A waiter that loses the
/// section to another thread parks again, and that thread's leave wakes the next.
fn leave_critical_section(e: &mut Engine, section: Ptr) {
    let w = ctx(e).world;
    let a = section.addr();
    let Some((owner, waiting)) = section_words(e, a) else {
        return leave_section_in_table(e, section);
    };
    let count_at = a.wrapping_add(8);
    let count = e.mem.u32(count_at);
    if count == 0 {
        return;
    }
    e.mem.set_u32(count_at, count - 1);
    if count == 1 {
        owner.store(0, Ordering::SeqCst);
        if waiting.load(Ordering::SeqCst) > 0 {
            if let Some(stats) = lock_stats() {
                stats.notifies.fetch_add(1, Ordering::Relaxed);
            }
            let parkers = guard(&w.section_parkers);
            if let Some(o) = parkers
                .iter()
                .find(|o| o.handles[0] == a && !o.woken.load(Ordering::SeqCst))
            {
                o.woken.store(true, Ordering::SeqCst);
                o.thread.unpark();
            }
        }
    }
}

// Real threads: replaces KERNEL32.DLL TryEnterCriticalSection (import)
fn try_enter_critical_section(e: &mut Engine, section: Ptr) -> i32 {
    let me = ctx(e).id;
    let a = section.addr();
    let Some((owner, _)) = section_words(e, a) else {
        return try_enter_section_in_table(e, section);
    };
    let count_at = a.wrapping_add(8);
    if owner.load(Ordering::Relaxed) == me {
        e.mem.set_u32(count_at, e.mem.u32(count_at).wrapping_add(1));
        return 1;
    }
    if take_section(owner, me) {
        e.mem.set_u32(count_at, 1);
        return 1;
    }
    0
}

/// A section's words made free with `spin` as its spin count (`InitializeCriticalSection*`,
/// `DeleteCriticalSection`).
fn section_reset(e: &mut Engine, section: Ptr, spin: u32) {
    let a = section.addr();
    match section_words(e, a) {
        Some((owner, waiting)) => {
            owner.store(0, Ordering::SeqCst);
            waiting.store(0, Ordering::SeqCst);
            e.mem.set_u32(a.wrapping_add(8), 0);
            e.mem.set_u32(a.wrapping_add(0x14), spin);
        }
        None => {
            guard(&ctx(e).world.sections).remove(&a);
        }
    }
}

/// The spin word Windows writes for a section given no spin count of its own
/// (`InitializeCriticalSection`, or `InitializeCriticalSectionAndSpinCount` with 0): 2000 tries,
/// with its dynamic-spin flag in the top byte. Measured on Windows 11, 32- and 64-bit
/// (measure/real-threads/cs-spin).
const DEFAULT_SECTION_SPIN: u32 = 0x0200_07d0;

// Real threads: replaces KERNEL32.DLL InitializeCriticalSection (import)
fn initialize_critical_section(e: &mut Engine, section: Ptr) {
    section_reset(e, section, DEFAULT_SECTION_SPIN);
}

// Real threads: replaces KERNEL32.DLL DeleteCriticalSection (import)
fn delete_critical_section(e: &mut Engine, section: Ptr) {
    section_reset(e, section, 0);
}

// Real threads: replaces KERNEL32.DLL InitializeCriticalSectionAndSpinCount (import)
fn initialize_critical_section_and_spin_count(e: &mut Engine, section: Ptr, spin: u32) -> i32 {
    let spin = if spin == 0 {
        DEFAULT_SECTION_SPIN
    } else {
        spin
    };
    section_reset(e, section, spin);
    1
}

/// [`enter_critical_section`] for a section not 4-aligned: the shared table ([`World::sections`]),
/// waiting by sleeping 0 ms (the exe's sections are aligned; this is a fallback).
fn enter_section_in_table(e: &mut Engine, section: Ptr) {
    let r = ctx(e);
    let (w, me) = (r.world, r.id);
    loop {
        {
            let mut table = guard(&w.sections);
            let s = table.entry(section.addr()).or_default();
            if s.owner == 0 || s.owner == me {
                s.owner = me;
                s.count += 1;
                return;
            }
        }
        keeping_table_last_error(e, |_| real_sleep(w, 0));
        main_stop_check(e);
    }
}

fn leave_section_in_table(e: &mut Engine, section: Ptr) {
    let w = ctx(e).world;
    let mut table = guard(&w.sections);
    if let Some(s) = table.get_mut(&section.addr()) {
        if s.count > 0 {
            s.count -= 1;
            if s.count == 0 {
                s.owner = 0;
            }
        }
    }
}

fn try_enter_section_in_table(e: &mut Engine, section: Ptr) -> i32 {
    let r = ctx(e);
    let (w, me) = (r.world, r.id);
    let mut table = guard(&w.sections);
    let s = table.entry(section.addr()).or_default();
    if s.owner == 0 || s.owner == me {
        s.owner = me;
        s.count += 1;
        1
    } else {
        0
    }
}

// Real threads: replaces KERNEL32.DLL Sleep (import)
/// Sleeps for real (`Sleep(0)` gives the rest of the time slice up); a safe point.
fn sleep(e: &mut Engine, ms: u32) {
    let started = timed_wait().then(std::time::Instant::now);
    keeping_table_last_error(e, |e| real_sleep(ctx(e).world, ms));
    if let Some(t) = started {
        let d = t.elapsed();
        if let Some(stats) = lock_stats() {
            let (kind, arg) = if role() == 0 { (0, ms) } else { (2, ctx(e).id) };
            stats.wait_at(kind, wait_site(e), arg, d);
        }
        hitch_wait(crate::hitch::WaitKind::Sleep, wait_site(e), d);
    }
    park_here_keeping(e);
    main_stop_check(e);
}

/// `SuspendThread` and `ResumeThread` with real threads (`units/platform.rs`, under the kernel
/// lock): whether any game thread that has run is now suspended, and a change, so a parked thread
/// looks at its count again.
pub(crate) fn suspends_changed(e: &mut Engine) {
    let Some(w) = e.real.as_ref().map(|r| r.world) else {
        return;
    };
    for (i, flag) in guard(&w.suspend_flags).iter() {
        let on = e.kernel.threads.list.get(*i).is_some_and(|t| {
            t.suspend_count > 0
                && !matches!(
                    t.state,
                    RunState::NotStarted | RunState::Finished { .. } | RunState::Stopped(_)
                )
        });
        flag.store(on, Ordering::SeqCst);
    }
    crate::thread_host::signal(e);
}

/// Under the kernel lock: while this game thread's suspend count is above 0 (`SuspendThread`),
/// it waits, not running game code, until `ResumeThread` brings it to 0. Windows stops a
/// suspended thread wherever it is; here it stops at its next platform call, wait or sleep (the
/// game suspends its task threads to end them at quit, `00c42f00`, then closes their handles).
fn park_if_suspended(e: &Engine) {
    let Some(r) = &e.real else { return };
    let (w, i, id) = (r.world, r.index, r.id);
    if i == 0 || !r.suspend.load(Ordering::Relaxed) {
        return;
    }
    let mut parked = false;
    while e
        .kernel
        .threads
        .list
        .get(i)
        .is_some_and(|t| t.suspend_count > 0)
    {
        if !parked {
            parked = true;
            note_state(e, || "suspended (SuspendThread)".to_string());
            // The suspend path ran (a line for the first few: the game suspends its task
            // threads at quit).
            if w.parks.fetch_add(1, Ordering::Relaxed) < PARK_REPORTS {
                eprintln!("real threads: game thread {id} suspended (SuspendThread), parked");
            }
            w.parked.fetch_add(1, Ordering::SeqCst);
        }
        w.kernel.wait_change(w, None);
    }
    if parked {
        w.parked.fetch_sub(1, Ordering::SeqCst);
        note_state(e, String::new);
    }
}

/// `SuspendThread` with real threads (`units/platform.rs`): a line for the first few calls, so a
/// run shows the suspend path ran (the game suspends its task threads at quit, `00c42f00`); the
/// thread then parks at its next platform call, wait or sleep ([`park_if_suspended`]).
pub(crate) fn suspend_called(e: &Engine, handle: u32, count: u32) {
    let Some(r) = &e.real else { return };
    if r.world.suspends.fetch_add(1, Ordering::Relaxed) < PARK_REPORTS {
        let id = e
            .kernel
            .threads
            .list
            .iter()
            .find(|t| t.handle == handle)
            .map_or(0, |t| t.id);
        eprintln!(
            "real threads: SuspendThread on game thread {id} (handle {handle:#x}, count {count}) by thread {}",
            r.id
        );
    }
}

/// How many park lines [`park_if_suspended`] prints at most.
const PARK_REPORTS: u32 = 16;

/// Not under the kernel lock (an interlocked operation, a section enter, after a sleep): parks
/// the thread if it was suspended. One load when it is not.
fn park_here(e: &Engine) {
    let Some(r) = &e.real else { return };
    let w = r.world;
    if r.suspend.load(Ordering::Relaxed) {
        w.kernel.lock(w);
        park_if_suspended(e);
        w.kernel.unlock();
    }
}

/// On the main thread: a game thread that stopped ends the run now (main's next frame end would,
/// but a loop waiting for that thread, such as a spin lock it held, never gets there).
fn main_stop_check(e: &Engine) {
    if let Some(r) = &e.real {
        if r.id == MAIN_THREAD_ID && r.world.any_stop.load(Ordering::Relaxed) {
            if let Some(why) = guard(&r.world.stopped).clone() {
                panic!("{why}");
            }
        }
    }
}

fn real_sleep(w: &World, ms: u32) {
    let started = lock_stats().map(|_| std::time::Instant::now());
    real_sleep_here(w, ms);
    if let (Some(stats), Some(t)) = (lock_stats(), started) {
        stats.sleep[role()].add(t.elapsed());
    }
}

fn real_sleep_here(w: &World, ms: u32) {
    w.safe_point();
    let held = w.kernel.release_all();
    let was = w.leave_guest();
    if ms == 0 {
        std::thread::yield_now();
    } else {
        std::thread::sleep(Duration::from_millis(u64::from(ms)));
    }
    if was {
        w.enter_guest();
    }
    w.kernel.take_again(w, held);
}

/// The real threads' host (`thread_host::host_for`): waits block for real.
pub struct Real;

impl ThreadHost for Real {
    /// Under the kernel lock (the wait imports hold it): until the objects are signalled, the
    /// thread parks, and only a change of one of its objects wakes it ([`World::wait_for_objects`],
    /// [`object_signalled`]), as Windows wakes a thread blocked in `WaitForSingleObject`; a timed wait
    /// ends at its deadline. On the main thread a game thread's stop ends the wait (the run stops).
    fn block(
        &self,
        e: &mut Engine,
        handles: &[u32],
        all: bool,
        deadline: Option<u64>,
        signalled: Signalled,
    ) -> bool {
        let w = ctx(e).world;
        let i = e.thread_index();
        let ready = |e: &Engine| {
            if all {
                handles.iter().all(|&h| signalled(e, h))
            } else {
                handles.iter().any(|&h| signalled(e, h))
            }
        };
        let mut waiting = false;
        let mut started = None;
        let mut waiter: Option<std::sync::Arc<Waiter>> = None;
        let ready = loop {
            park_if_suspended(e);
            if ready(e) {
                break true;
            }
            let now = e.clock_now_us();
            if deadline.is_some_and(|d| now >= d) {
                break false;
            }
            if i == 0 {
                if let Some(why) = guard(&w.stopped).clone() {
                    panic!("{why}");
                }
            }
            if !waiting {
                waiting = true;
                started = timed_wait().then(std::time::Instant::now);
                note_state(e, || {
                    let list: Vec<String> = handles.iter().map(|h| format!("{h:x}")).collect();
                    format!(
                        "waiting on {} of handles [{}]",
                        if all { "all" } else { "any" },
                        list.join(", ")
                    )
                });
                if let Some(t) = e.kernel.threads.list.get_mut(i) {
                    t.state = RunState::Waiting {
                        handles: handles.to_vec(),
                        all,
                        deadline,
                    };
                }
            }
            let timeout = deadline.map(|d| Duration::from_micros(d - now));
            if waiter.is_none() {
                let me = std::sync::Arc::new(Waiter {
                    thread: std::thread::current(),
                    handles: handles.to_vec(),
                    woken: AtomicBool::new(false),
                    all,
                });
                guard(&w.waiters).push(std::sync::Arc::clone(&me));
                w.waiters_n.fetch_add(1, Ordering::SeqCst);
                waiter = Some(me);
                // Listed, then looked at again: an event or a semaphore set off the kernel lock
                // ([`sync`]) before the listing, by a thread that found no waiter listed, is seen
                // here (the release changes the state, then looks at the count of listed waiters).
                if ready(e) {
                    break true;
                }
            }
            let me = waiter.as_ref().expect("listed above");
            keeping_table_last_error(e, |_| w.wait_for_objects(me, timeout));
        };
        if let Some(me) = waiter {
            guard(&w.waiters).retain(|o| !std::sync::Arc::ptr_eq(o, &me));
            w.waiters_n.fetch_sub(1, Ordering::SeqCst);
        }
        if let Some(t) = started {
            let d = t.elapsed();
            if let Some(stats) = lock_stats() {
                stats.object[role()].add(d);
                let (kind, arg) = if role() == 0 {
                    (1, handles.first().copied().unwrap_or(0))
                } else {
                    (3, ctx(e).id)
                };
                stats.wait_at(kind, wait_site(e), arg, d);
            }
            hitch_wait(crate::hitch::WaitKind::Object, wait_site(e), d);
        }
        if waiting {
            note_state(e, String::new);
            if let Some(t) = e.kernel.threads.list.get_mut(i) {
                t.state = RunState::Running;
            }
        }
        ready
    }

    fn sleep(&self, e: &mut Engine, ms: u32, _signalled: Signalled) {
        // Under a platform function's hold (`ov_read`'s game thread waiting for its decoder) the sleep gives the lock
        // back: the thread's last-error code is kept across it.
        keeping_table_last_error(e, |e| real_sleep(ctx(e).world, ms));
        park_here_keeping(e);
        main_stop_check(e);
    }

    fn exit(&self, e: &mut Engine, code: u32) {
        assert!(
            !crate::thread_host::on_main(e),
            "ExitThread on the main thread ends the process (not provided)"
        );
        std::panic::resume_unwind(Box::new(ThreadExit(code)));
    }
}

/// `TlsAlloc` or `TlsFree` of `index` (the platform's, under the kernel lock): with real threads
/// the index's value on every thread reads 0 from now on, as Windows clears it on every thread
/// (the stepped host's table forgets them, `units/platform.rs`). The lock-free maps
/// (`0044dfc0`) keep each thread's accessor in an index of their own and free it with the map,
/// so a later map that gets the same index must not find the old map's freed accessor.
pub(crate) fn tls_index_reset(e: &Engine, index: u32) {
    if let Some(r) = &e.real {
        if let Some(generation) = r.world.tls_gen.get(index as usize) {
            generation.fetch_add(1, Ordering::AcqRel);
        }
    }
}

/// How many words of a thread's last calls [`ThreadRecord`] keeps, and of its call stack.
const RECORD_CALLS: usize = 32;
const RECORD_STACK: usize = 64;

/// `NV_REAL_DUMP` (a diagnostic, set to anything): every game thread keeps a record of what it
/// does, printed for all threads when one stops ([`dump_threads`]); with it, a value a thread
/// read from a freed thread-local storage index is reported ([`stale_tls`]). Read once.
fn dump_from_env() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("NV_REAL_DUMP").is_some() || hang_dump_secs().is_some())
}

/// `NV_HANG_DUMP=SECS` (a diagnostic, off unless set; `0` or `off` is off, a value that is no number 10 s): the
/// records of `NV_REAL_DUMP` are kept, and a watchdog thread ([`watch_for_hangs`]) prints [`dump_threads`] when main
/// has begun no frame for SECS seconds, and once more SECS later if still none: a freeze then says where every game
/// thread is, what it waits for and who holds it. Read once. Keeping those records makes the game
/// much slower and can change when a freeze shows; it is deliberately no test variable (a play run
/// keeps the player's settings). Its dumps share the run's limit of three with the stop dumps.
fn hang_dump_secs() -> Option<u64> {
    static SECS: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    *SECS.get_or_init(|| hang_secs(std::env::var("NV_HANG_DUMP").ok().as_deref()))
}

/// [`hang_dump_secs`]'s reading of the switch's value.
fn hang_secs(value: Option<&str>) -> Option<u64> {
    match value?.trim() {
        "" | "0" | "off" => None,
        v => Some(v.parse::<u64>().unwrap_or(10).max(1)),
    }
}

/// Whether `still` seconds without a new frame print a dump ([`watch_for_hangs`]): `secs` and `2 * secs` after the
/// last frame, and only once main has begun a first one (the start-up before it can be long).
fn hang_dump_due(frames: u64, still: u64, secs: u64) -> bool {
    frames > 0 && (still == secs || still == 2 * secs)
}

/// `NV_HANG_DUMP`'s watchdog: a thread of its own that looks at main's frame count once a second and, when it has
/// not moved for `secs` seconds (and `2 * secs`), prints [`dump_threads`]. Nothing else: it changes no state and
/// takes no lock but the dump's own brief ones.
fn watch_for_hangs(world: &'static World, secs: u64) {
    let watch = move || {
        let mut seen = world.frames.load(Ordering::Relaxed);
        let mut still = 0u64;
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let now = world.frames.load(Ordering::Relaxed);
            if now != seen {
                seen = now;
                still = 0;
                continue;
            }
            still += 1;
            if hang_dump_due(now, still, secs) {
                dump_threads(
                    world,
                    &format!("NV_HANG_DUMP: no frame for {still} s; main has begun {now} frames"),
                );
            }
        }
    };
    if let Err(err) = std::thread::Builder::new()
        .name("hang watch".into())
        .spawn(watch)
    {
        eprintln!("NV_HANG_DUMP: the watchdog thread did not start ({err})");
    }
}

/// The records of every game thread ([`World::dump`]).
#[derive(Default)]
struct Dump {
    records: Mutex<Vec<std::sync::Arc<ThreadRecord>>>,
    /// Dumps printed (at most [`DUMPS`]) and stale values reported (at most [`STALE_REPORTS`]).
    dumps: AtomicU32,
    stale: AtomicU32,
}

const DUMPS: u32 = 3;
const STALE_REPORTS: u32 = 40;

/// What one game thread is doing, written by it and read by [`dump_threads`] on any thread: its
/// last calls (the functions it entered, oldest overwritten), its call stack, the kernel lock
/// token of the OS thread it last ran on and what it waits for.
struct ThreadRecord {
    id: u32,
    calls: [AtomicU32; RECORD_CALLS],
    count: AtomicU32,
    stack: [AtomicU32; RECORD_STACK],
    depth: AtomicU32,
    token: AtomicU64,
    state: Mutex<String>,
}

impl ThreadRecord {
    fn new(id: u32) -> Self {
        ThreadRecord {
            id,
            calls: std::array::from_fn(|_| AtomicU32::new(0)),
            count: AtomicU32::new(0),
            stack: std::array::from_fn(|_| AtomicU32::new(0)),
            depth: AtomicU32::new(0),
            token: AtomicU64::new(0),
            state: Mutex::new(String::new()),
        }
    }
}

/// `NV_REAL_DUMP`'s call hook (`Engine::call_hook`): a call entered (its function goes on the
/// record's last calls and call stack) or left.
fn record_call(e: &mut Engine, addr: u32, leaving: bool) {
    let Some(record) = e.real.as_ref().and_then(|r| r.record.as_deref()) else {
        return;
    };
    let depth = e.call_stack.len();
    if leaving {
        record.depth.store(depth as u32, Ordering::Relaxed);
        return;
    }
    let n = record.count.fetch_add(1, Ordering::Relaxed);
    record.calls[n as usize % RECORD_CALLS].store(addr, Ordering::Relaxed);
    if depth < RECORD_STACK {
        record.stack[depth].store(addr, Ordering::Relaxed);
    }
    record.depth.store(depth as u32 + 1, Ordering::Relaxed);
    record.token.store(token(), Ordering::Relaxed);
}

/// `NV_REAL_DUMP`: what the thread of `e` waits for from now on (empty: nothing).
fn note_state(e: &Engine, state: impl FnOnce() -> String) {
    if let Some(record) = e.real.as_ref().and_then(|r| r.record.as_deref()) {
        *guard(&record.state) = state();
    }
}

/// `NV_REAL_DUMP`: a thread read a thread-local storage value set before its index was freed or
/// handed out again (it reads 0, as on Windows): reported with the block the old value pointed
/// at, when the freed-block check knows it (`NV_BLOCK_CHECK=...,freed`).
#[cold]
fn stale_tls(e: &Engine, index: u32, value: u32) {
    let Some(r) = &e.real else { return };
    let Some(dump) = &r.world.dump else { return };
    if dump.stale.fetch_add(1, Ordering::Relaxed) >= STALE_REPORTS {
        return;
    }
    let block = e
        .mem
        .freed_block_info(value)
        .map_or_else(String::new, |b| format!("; {b}"));
    let at: Vec<String> = e
        .call_stack
        .iter()
        .rev()
        .take(6)
        .map(|a| format!("{a:08x}"))
        .collect();
    eprintln!(
        "real threads: thread {} read TLS index {index} after it was freed or handed out again \
         (in {}): its old value {value:08x} reads 0{block}",
        r.id,
        at.join(" < ")
    );
}

/// `NV_REAL_DUMP`: prints every game thread's record (the function it is in, its call stack's
/// top, its last calls, what it waits for), the critical sections each holds and the kernel
/// lock's holder, headed by `why`. At most [`DUMPS`] times a run.
pub(crate) fn dump_threads(w: &World, why: &str) {
    let Some(dump) = &w.dump else { return };
    if dump.dumps.fetch_add(1, Ordering::Relaxed) >= DUMPS {
        return;
    }
    let hex = |v: &[u32]| {
        v.iter()
            .map(|a| format!("{a:08x}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let owner = w.kernel.owner.load(Ordering::Relaxed);
    let sections: Vec<(u32, Section)> = lock_briefly(&w.sections)
        .map(|table| table.iter().map(|(&a, &s)| (a, s)).collect())
        .unwrap_or_default();
    let records: Vec<std::sync::Arc<ThreadRecord>> = lock_briefly(&dump.records)
        .map(|list| list.clone())
        .unwrap_or_default();
    let mut out = format!("real threads: dump ({why})\n");
    for (name, lock) in [("kernel", &w.kernel), ("device", &w.device)] {
        if lock.owner.load(Ordering::Relaxed) != 0 {
            let thread = lock.holder.load(Ordering::Relaxed);
            let call = call_words(w, lock.holder_call.load(Ordering::Relaxed));
            let site = site_words(lock.holder_site.load(Ordering::Relaxed));
            out.push_str(&format!(
                "  the {name} lock: held by thread {thread} (0: main or the host); call [{call}]; site [{site}]\n"
            ));
        }
    }
    for r in &records {
        let depth = r.depth.load(Ordering::Relaxed) as usize;
        let stack: Vec<u32> = (0..depth.min(RECORD_STACK))
            .rev()
            .take(12)
            .map(|i| r.stack[i].load(Ordering::Relaxed))
            .collect();
        let n = r.count.load(Ordering::Relaxed) as usize;
        let calls: Vec<u32> = (n.saturating_sub(RECORD_CALLS)..n)
            .map(|k| r.calls[k % RECORD_CALLS].load(Ordering::Relaxed))
            .collect();
        let held: Vec<String> = sections
            .iter()
            .filter(|(_, s)| s.owner == r.id && s.count > 0)
            .map(|(a, s)| format!("{a:08x} x{}", s.count))
            .collect();
        let state = lock_briefly(&r.state)
            .map(|s| s.clone())
            .unwrap_or_default();
        let kernel = if owner != 0 && owner == r.token.load(Ordering::Relaxed) {
            ", holds the kernel lock"
        } else {
            ""
        };
        out.push_str(&format!(
            "  thread {}: in {} (depth {depth}){kernel}; {}; critical sections held: [{}]\n    \
             call stack, innermost first: {}\n    last {} calls, oldest first: {}\n",
            r.id,
            stack
                .first()
                .map_or_else(|| "-".to_string(), |a| format!("{a:08x}")),
            if state.is_empty() { "running" } else { &state },
            held.join(", "),
            hex(&stack),
            calls.len(),
            hex(&calls)
        ));
    }
    eprint!("{out}");
}

/// `m` locked, waiting up to 100 ms for it ([`dump_threads`] runs on a stopping thread: a lock
/// held by a thread that is stuck must not stop the dump); `None` when it stays held.
fn lock_briefly<T>(m: &Mutex<T>) -> Option<MutexGuard<'_, T>> {
    for _ in 0..100 {
        match m.try_lock() {
            Ok(g) => return Some(g),
            Err(std::sync::TryLockError::Poisoned(p)) => return Some(p.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) => {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }
    None
}

/// The main thread stopped (`thread_host`'s main coroutine): [`dump_threads`] when the dump is on.
pub(crate) fn main_stopped(e: &Engine, why: &str) {
    if let Some(r) = &e.real {
        dump_threads(r.world, &format!("main stopped: {why}"));
    }
}

// ---------------------------------------------------------------------------------------------
// Helpers: engines for fork-join work inside a game thread's call (the parallel render's culling
// walk, `NV_PAR_RENDER`). Not game threads: no handle, not in the thread list, never seen by the
// game; each is made like a game thread's engine (`World::context`: the shared memory view, its own
// call cache, guest stack and TLS block) and runs only while the thread that forked waits for it.
// ---------------------------------------------------------------------------------------------

/// The first id a helper answers `GetCurrentThreadId` with (game threads have small ids).
const HELPER_ID_BASE: u32 = 0x0001_0000;
/// The first thread index a helper takes: its guest stack's slot in its engine, past every game
/// thread's (the thread list holds a few dozen), so `SuspendThread` of a game thread never finds it.
const HELPER_INDEX_BASE: usize = 1000;

/// The most helpers a pool can have: the slots of [`crate::mem::HELPER_AREA`] but the last, the
/// drawing helper's ([`DRAW_SLOT`]).
pub const MOST_HELPERS: usize = ((crate::mem::HELPER_AREA.end - crate::mem::HELPER_AREA.start)
    / crate::mem::HELPER_SLOT) as usize
    - 1;

/// Whether a pool of `helpers` fits the helper area beside the drawing helper's slot (one helper
/// at least).
fn pool_fits(helpers: usize) -> bool {
    helpers != 0 && helpers <= MOST_HELPERS
}

/// A job for [`fork_join`]: called once on each helper with its engine and number (1 to n), and on
/// the caller with number 0.
pub type HelperJob<'a> = &'a (dyn Fn(&mut Engine, usize) + Sync);

/// What the helpers and the caller of [`fork_join`] share.
struct Pool {
    /// The helpers made so far.
    count: usize,
    state: Mutex<PoolState>,
    /// A new job (the generation moved on).
    start: Condvar,
    /// The last helper of a job finished.
    done: Condvar,
    /// The run the pool was made in: its kernel ([`crate::units::platform::KernelRef::id`]) and
    /// its real threads' world (none with stepped threads). The helpers' engines are views of that
    /// run's memory and aliases of its kernel and device state, so no other run may fork on them.
    kernel: usize,
    world: Option<usize>,
    /// A [`fork_join`] is running: a second caller at the same time would overwrite the job.
    busy: std::sync::atomic::AtomicBool,
}

struct PoolState {
    generation: u64,
    /// The job, its lifetime erased: [`fork_join`] waits for every helper before it returns.
    job: Option<HelperJob<'static>>,
    /// The caller's x87 control word, which the helpers take for the job.
    control_word: u16,
    /// Helpers that have still to take the job (each takes it once), and helpers running it.
    to_take: usize,
    running: usize,
    /// The helpers this job runs on (numbers 1 to it); the pool's others skip it.
    helpers: usize,
    /// The first helper's panic in this job, resumed on the caller.
    panic: Option<Box<dyn std::any::Any + Send>>,
}

impl Pool {
    /// Stops a caller from another run than the pool's (`kernel`: its kernel's id; `world`: its
    /// real threads' world, none with stepped threads).
    fn assert_same_run(&self, kernel: usize, world: Option<usize>) {
        assert!(
            self.kernel == kernel && self.world == world,
            "fork_join: the helper pool belongs to another run (its helpers' engines are views of \
             that run's memory and kernel); one run per process may fork"
        );
    }
}

static POOL: std::sync::OnceLock<&'static Pool> = std::sync::OnceLock::new();

thread_local! {
    /// This OS thread is a helper: it never forks itself.
    static HELPER: Cell<bool> = const { Cell::new(false) };
}

/// Runs `job` on `helpers` helper engines (numbers 1 to `helpers`, each on its own OS thread, made
/// at the first call) and on `e` itself (number 0) at the same time, and returns when all are done.
/// Each helper takes the caller's x87 control word (and with real threads counts as running game
/// code for the page barrier while it works). With stepped threads the memory becomes shared at the
/// first call. False (nothing run) on a helper, with a memory diagnostic that keeps memory unshared,
/// for more than [`MOST_HELPERS`], or when the pool was made with fewer helpers (a pool with more
/// runs the job on its first `helpers`). A helper's panic, or one in the caller's own part, is
/// resumed here after every helper is done.
///
/// The helpers take nothing from the game's heap: each has its TLS block and its stack for locals
/// at a fixed place of its own ([`crate::mem::HELPER_AREA`]). So a run lays the game's memory out
/// the same whether it forks or not, and when: every block the game allocates has the address it
/// has without the helpers.
///
/// One pool per process, for the run that first forks: a caller from another run (another
/// engine's kernel, as a second test in the same binary would be) stops with a panic. One caller
/// at a time: a call while another runs (from another thread, or from inside a job) stops too.
pub fn fork_join(e: &mut Engine, helpers: usize, job: HelperJob<'_>) -> bool {
    fork(e, helpers, job, true)
}

/// As [`fork_join`], for a job that is shared work every one of them takes pieces of until none
/// is left (the caller's own part returns when the work is done): a helper that has not started
/// the job when the caller's part ends does not run it, so the caller never waits for a helper
/// that is still waking; it waits only for those that are in the job. The job may thus run on
/// fewer than `helpers` helpers, or on none.
pub fn fork_join_first(e: &mut Engine, helpers: usize, job: HelperJob<'_>) -> bool {
    fork(e, helpers, job, false)
}

/// [`fork_join`] (`every`: each helper runs the job) or [`fork_join_first`].
fn fork(e: &mut Engine, helpers: usize, job: HelperJob<'_>, every: bool) -> bool {
    if !pool_fits(helpers) || HELPER.with(Cell::get) {
        return false;
    }
    // A per-call diagnostic (a trace, a profile, a call log) sees the caller's calls only: the
    // caller does the work alone, so its record stays whole.
    if diagnostic_on(e).is_some() {
        return false;
    }
    // A typed family's dual run changes a guest word and then its mirror, one access at a time
    // (`typed::moved::Store::Dual`): the helpers would run game code beside it, so the caller does
    // the work alone.
    if e.typed_any_dual() {
        return false;
    }
    let world = e.real.as_ref().map(|r| r.world);
    let world_id = world.map(|w| w as *const World as usize);
    // Before anything changes: a caller from another run stops with its memory still its own.
    if let Some(pool) = POOL.get() {
        pool.assert_same_run(e.kernel.id(), world_id);
    }
    // With stepped threads the helpers run inside the caller's turn (it waits for them), so the run
    // stays as deterministic as stepped threads are. Their engines alias the kernel and the device
    // state and view the memory, so those live for good from here, as `start` makes them.
    if world.is_none() && !e.mem.is_shared() {
        if !e.mem.can_share() {
            return false;
        }
        e.kernel.leak();
        e.device.leak();
        e.mem.start_sharing();
    }
    let pool = *POOL.get_or_init(|| make_pool(e, world, helpers));
    // And once more with the pool in hand: of two runs that both found no pool above, one made it
    // and the other got it here; its helpers view the maker's memory, so the other stops too. By
    // then, with stepped threads, the other has already been changed just above: its memory may be
    // shared and its kernel and device state leaked (they live until the process ends). Only tests
    // run two engines' runs in one process, so only a test can get here.
    pool.assert_same_run(e.kernel.id(), world_id);
    if pool.count < helpers {
        return false;
    }
    assert!(
        pool.busy
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok(),
        "fork_join: called while another fork_join runs (one caller at a time)"
    );
    struct Busy(&'static Pool);
    impl Drop for Busy {
        fn drop(&mut self) {
            self.0.busy.store(false, Ordering::SeqCst);
        }
    }
    let _busy = Busy(pool);
    // SAFETY: the job's borrow is erased only while a helper may run it: a helper takes the
    // reference under the state lock and is counted in `running` from then until it is done, and
    // this function does not return (or unwind) before no helper may take it any more (`to_take`
    // 0, or the job withdrawn under the lock) and `running` is back to 0 (`Join` waits for both
    // when dropped); a helper does not use its copy of the reference after it counts itself done;
    // no other call replaces the job meanwhile (`busy`).
    let erased: HelperJob<'static> =
        unsafe { std::mem::transmute::<HelperJob<'_>, HelperJob<'static>>(job) };
    // The caller's x87 control word as `FSTCW` reads it (the engine's copy, which the register
    // always matches): each helper takes both for the job.
    let control_word = crate::units::crt::x87_control_word(e);
    {
        let mut s = guard(&pool.state);
        s.job = Some(erased);
        s.control_word = control_word;
        s.to_take = helpers;
        s.running = 0;
        s.helpers = helpers;
        s.panic = None;
        s.generation += 1;
        pool.start.notify_all();
    }
    // While it waits the caller is not running game code: a barrier another thread asks for (it
    // waits for every counted thread) must not wait for it while it waits for a helper that the
    // barrier holds in `enter_guest` or at a safe point.
    struct Join(&'static Pool, Option<&'static World>, bool);
    impl Drop for Join {
        fn drop(&mut self) {
            let counted = self.1.is_some_and(World::leave_guest);
            let mut s = guard(&self.0.state);
            if !self.2 {
                // The work is done: a helper that has not taken the job yet finds none.
                s.job = None;
                s.to_take = 0;
            }
            while s.running != 0 || s.to_take != 0 {
                s = wait(&self.0.done, s);
            }
            s.job = None;
            drop(s);
            if counted {
                if let Some(world) = self.1 {
                    world.enter_guest();
                }
            }
        }
    }
    let join = Join(pool, world, every);
    // The caller's own part. With stepped threads no time slice ends inside it: a switch there
    // would run another game thread beside the helpers, which otherwise run only while every game
    // thread stands still. (A wake asked for meanwhile sets the hook itself; it is then kept.)
    // Such a wake (a platform signal during the caller's part, thread_host) would stretch the
    // caller's slice and make two repeatable runs differ; the parallel walk's part makes no
    // platform signal call today, so it cannot happen now: a job that signals must not run here.
    let hook = e.slice_hook.take();
    let own = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(e, 0)));
    if e.slice_hook.is_none() {
        e.slice_hook = hook;
    }
    drop(join);
    if let Err(payload) = own {
        std::panic::resume_unwind(payload);
    }
    let panic = guard(&pool.state).panic.take();
    if let Some(payload) = panic {
        std::panic::resume_unwind(payload);
    }
    true
}

/// On a caller's own engine, around a [`fork_join`] in which it does a part of the work itself:
/// puts `f` at `addr` on this engine alone and answers what was there, to be put back the same way
/// after (the parallel render logs the accumulator calls a fade node makes while main walks its
/// share, as [`helper_register`] does on a helper). `None`, and nothing changed: on a helper; when
/// no plain function is registered there; or when `addr` is a typed family's member (a function
/// registered over a member sends its whole family by address on this engine for good, which a
/// helper's engine can bear and a game thread's cannot).
pub fn caller_swap(e: &mut Engine, addr: u32, f: AbiFn) -> Option<AbiFn> {
    if HELPER.with(Cell::get) || e.typed.is_member(addr) {
        return None;
    }
    let old = e.registered_fn(addr)?;
    e.register_here(addr, f);
    Some(old)
}

/// On a helper's own engine, inside a [`fork_join`] job: `f` at `addr` for this engine alone (the
/// parallel render logs the accumulator calls a fade node makes, instead of running them, while a
/// helper walks). False, and nothing changed, on any other thread.
pub fn helper_register(e: &mut Engine, addr: u32, f: AbiFn) -> bool {
    if !HELPER.with(Cell::get) {
        return false;
    }
    e.register_here(addr, f);
    true
}

/// The pool and its helpers' OS threads, each with an engine made on this thread.
fn make_pool(e: &mut Engine, world: Option<&'static World>, helpers: usize) -> &'static Pool {
    let pool: &'static Pool = Box::leak(Box::new(Pool {
        count: helpers,
        state: Mutex::new(PoolState {
            generation: 0,
            job: None,
            control_word: 0,
            to_take: 0,
            running: 0,
            helpers: 0,
            panic: None,
        }),
        start: Condvar::new(),
        done: Condvar::new(),
        kernel: e.kernel.id(),
        world: world.map(|w| w as *const World as usize),
        busy: std::sync::atomic::AtomicBool::new(false),
    }));
    for number in 1..=helpers {
        let id = HELPER_ID_BASE + u32::try_from(number).unwrap_or(0);
        let mut helper = match world {
            Some(world) => world.context(id, HELPER_INDEX_BASE + number),
            None => e.helper_context(),
        };
        // Its TLS block and stack for locals at its own fixed place outside the heap, so the
        // helpers take no heap block: the game's memory is laid out as in a run without them.
        let slot = u32::try_from(number - 1).unwrap_or(u32::MAX);
        helper.place_thread_memory(
            crate::mem::HELPER_AREA.start + slot * crate::mem::HELPER_SLOT,
            crate::mem::HELPER_SLOT,
        );
        let engine = SendEngine(Box::new(helper));
        std::thread::Builder::new()
            .name(format!("render helper {number}"))
            .stack_size(THREAD_STACK)
            .spawn(move || {
                qos::thread_started();
                run_helper(engine, world, pool, number)
            })
            .expect("a render helper thread");
    }
    pool
}

/// A helper's body: waits for each job, runs it on its engine, counts itself done.
fn run_helper(
    engine: SendEngine,
    world: Option<&'static World>,
    pool: &'static Pool,
    number: usize,
) {
    HELPER.with(|h| h.set(true));
    let mut e = engine.0;
    let mut seen = 0u64;
    loop {
        let (job, control_word) = {
            let mut s = guard(&pool.state);
            while s.generation == seen {
                s = wait(&pool.start, s);
            }
            seen = s.generation;
            // A job for fewer helpers than the pool has: not this one's (it isn't counted, and
            // the caller may return before it would finish).
            if number > s.helpers {
                continue;
            }
            match s.job {
                // Taken under the lock: from here the caller waits for this helper.
                Some(job) => {
                    s.to_take -= 1;
                    s.running += 1;
                    (job, s.control_word)
                }
                // No job any more (the caller's part of a `fork_join_first` ended first).
                None => continue,
            }
        };
        if world.is_some() {
            sync_registered(&mut e);
        }
        // The engine's copy (what `FSTCW` reads, and what the CRT's `fabs` saves and restores
        // through `_ctrlfp`) and the register both: with the register alone, the helper's first
        // `fabs` would load its own block's default word, 53-bit precision.
        crate::units::crt::set_x87_control_word(&mut e, control_word);
        if let Some(world) = world {
            world.enter_guest();
        }
        let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(&mut e, number)));
        if let Some(world) = world {
            world.leave_guest();
        }
        let mut s = guard(&pool.state);
        if let Err(payload) = out {
            s.panic.get_or_insert(payload);
        }
        s.running -= 1;
        if s.running == 0 && s.to_take == 0 {
            pool.done.notify_all();
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The drawing helper (step 2: the world's draw on a thread of its own, measure/scope-1111/PLAN.md
// piece 7): one engine that runs a job posted to it beside the thread that posted it, which goes
// on and joins it later, where `fork_join`'s helpers run only while their caller waits. Not a game
// thread either: no handle, not in the thread list, never seen by the game. Its TLS block and
// stack for locals are the last slot of `HELPER_AREA` ([`DRAW_SLOT`]), which the pool never takes.
// ---------------------------------------------------------------------------------------------

/// The drawing helper's slot of [`crate::mem::HELPER_AREA`]: the one past the pool's.
const DRAW_SLOT: u32 = MOST_HELPERS as u32;
// The area's last slot, and no pool slot: the drawing helper's TLS block and stack are nobody
// else's, and nothing past the area (the extenders' code begins there).
const _: () = assert!(
    crate::mem::HELPER_AREA.start + (DRAW_SLOT + 1) * crate::mem::HELPER_SLOT
        == crate::mem::HELPER_AREA.end
        && MOST_HELPERS as u32 <= DRAW_SLOT
);
/// The id the drawing helper answers `GetCurrentThreadId` with, and its thread index: past the
/// pool's.
const DRAW_ID: u32 = HELPER_ID_BASE + 0x100;
const DRAW_INDEX: usize = HELPER_INDEX_BASE + 0x100;

/// A job for [`post_draw`]: run once on the drawing helper's engine.
pub type DrawJob = Box<dyn FnOnce(&mut Engine) + Send>;

/// The drawing helper and what it shares with the thread that posts to it.
struct DrawHelper {
    state: Mutex<DrawState>,
    /// The job may run.
    start: Condvar,
    /// The job finished.
    done: Condvar,
    /// The run it was made in, as [`Pool`]'s.
    kernel: usize,
    world: Option<usize>,
}

#[derive(Default)]
struct DrawState {
    /// A job is posted and not joined yet.
    posted: bool,
    /// The job, until the helper takes it.
    job: Option<DrawJob>,
    /// It may run now: at once with real threads, once its poster waits for it with stepped ones.
    go: bool,
    finished: bool,
    /// The poster's x87 control word, which the helper takes for the job.
    control_word: u16,
    /// The job's panic, resumed at [`join_draw`].
    panic: Option<Box<dyn std::any::Any + Send>>,
}

impl DrawHelper {
    /// Stops a poster from another run than the helper's, as [`Pool::assert_same_run`].
    fn assert_same_run(&self, kernel: usize, world: Option<usize>) {
        assert!(
            self.kernel == kernel && self.world == world,
            "post_draw: the drawing helper belongs to another run (its engine is a view of that \
             run's memory and kernel); one run per process may post"
        );
    }
}

static DRAW: std::sync::OnceLock<&'static DrawHelper> = std::sync::OnceLock::new();

thread_local! {
    /// This OS thread is the drawing helper.
    static DRAW_HELPER: Cell<bool> = const { Cell::new(false) };
}

/// Whether this OS thread is the drawing helper (the device model sends its calls to the drawing
/// side's state and command slot).
pub fn on_draw_helper() -> bool {
    DRAW_HELPER.with(Cell::get)
}

/// Posts `job` to the drawing helper (made at the first post, on an OS thread named `nv-draw`),
/// which takes the poster's x87 control word for it (the engine's copy and the register, as
/// `FLDCW` loads them). With real threads it starts at once, counted as running game code for the
/// page barrier while it runs; with stepped threads it runs when the poster waits for it
/// ([`wait_draw`], [`join_draw`]), so a run stays deterministic: the job's place in the run is the
/// poster's wait. Answers false and posts nothing (the poster does the work itself) on a helper,
/// while a typed family runs dual (`typed::moved::Store::Dual`, as [`fork_join`]), while a per-call
/// diagnostic is on (its record stays whole), while an earlier job is posted and not joined, or
/// when the memory cannot be shared (a memory diagnostic). With stepped threads the memory becomes
/// shared at the first post, as `fork_join` makes it. One drawing helper per process, for the run
/// that first posts: a poster from another run stops with a panic.
///
/// The job's thread, as the game sees it: with stepped threads it runs as the poster (main):
/// `GetCurrentThreadId` answers main's id and the TLS and FLS values are main's. With real threads
/// it is a thread of its own, id `DRAW_ID` (0x10100), whose TLS and FLS values start empty (a slot
/// main set reads 0 there), as a new thread's do; a guest lock main holds (a critical section, a
/// spin lock owned by thread id) is waited for as by any other thread. A stop in the job (an
/// untranslated function, a fault) is a stop of the run, as a game thread's is: it names
/// `nv-draw` and the job's innermost functions, and a thread waiting on a lock the job held stops
/// with it; the payload comes back at [`join_draw`].
pub fn post_draw(e: &mut Engine, job: DrawJob) -> bool {
    if HELPER.with(Cell::get)
        || on_draw_helper()
        || e.typed_any_dual()
        || diagnostic_on(e).is_some()
    {
        return false;
    }
    let world = e.real.as_ref().map(|r| r.world);
    let world_id = world.map(|w| w as *const World as usize);
    if let Some(d) = DRAW.get() {
        d.assert_same_run(e.kernel.id(), world_id);
        if guard(&d.state).posted {
            return false;
        }
    }
    if world.is_none() && !e.mem.is_shared() {
        if !e.mem.can_share() {
            return false;
        }
        e.kernel.leak();
        e.device.leak();
        e.mem.start_sharing();
    }
    let d = *DRAW.get_or_init(|| make_draw_helper(e, world));
    d.assert_same_run(e.kernel.id(), world_id);
    let control_word = crate::units::crt::x87_control_word(e);
    {
        let mut s = guard(&d.state);
        if s.posted {
            return false;
        }
        s.posted = true;
        s.finished = false;
        s.panic = None;
        s.control_word = control_word;
        s.job = Some(job);
        s.go = world.is_some();
    }
    d.start.notify_all();
    true
}

/// Whether [`post_draw`] would take a job from `e` now: false where it would refuse (on a helper,
/// while a typed family runs dual, while a per-call diagnostic is on, while a job is posted, or
/// when the memory cannot be shared). Posts nothing and changes nothing, so a poster can ask
/// before it makes what the job needs (the drawing thread's cut, `crate::draw_thread`).
pub fn draw_post_ready(e: &Engine) -> bool {
    if HELPER.with(Cell::get)
        || on_draw_helper()
        || e.typed_any_dual()
        || diagnostic_on(e).is_some()
        || draw_posted()
    {
        return false;
    }
    e.real.is_some() || e.mem.is_shared() || e.mem.can_share()
}

/// Whether a job is posted to the drawing helper and not joined yet.
pub fn draw_posted() -> bool {
    DRAW.get().is_some_and(|d| guard(&d.state).posted)
}

/// Returns once the posted job has finished; with stepped threads it runs now, while the poster
/// waits. False when none is posted. The poster does not count as running game code while it
/// waits, so a barrier does not wait for it, and it gives back the kernel and device locks it
/// holds until the job is done (the job's platform and device calls take them), as a wait on an
/// object gives back the kernel lock. The job's panic waits for [`join_draw`].
pub fn wait_draw(e: &Engine) -> bool {
    let Some(d) = DRAW.get() else {
        return false;
    };
    {
        let mut s = guard(&d.state);
        if !s.posted {
            return false;
        }
        if s.finished {
            return true;
        }
        s.go = true;
    }
    d.start.notify_all();
    let world = e.real.as_ref().map(|r| r.world);
    let held = world.map(|w| (w.kernel.release_all(), w.device.release_all()));
    let counted = world.is_some_and(World::leave_guest);
    let mut s = guard(&d.state);
    while !s.finished {
        s = wait(&d.done, s);
    }
    drop(s);
    if let Some(world) = world {
        if counted {
            world.enter_guest();
        }
        // In the order they are taken: the device lock around a device call's kernel calls.
        let (kernel, device) = held.unwrap_or_default();
        world.device.take_again(world, device);
        world.kernel.take_again(world, kernel);
    }
    true
}

/// What [`finish_draw_at_exit`] found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawAtExit {
    /// No job was posted (or it was joined already).
    None,
    /// A job that had not started (stepped threads run it only when the poster waits; real ones
    /// once the helper wakes) is dropped unrun.
    Dropped,
    /// The job finished (at once or within the limit) and is joined; a panic it had is dropped.
    Joined,
    /// The job was still running at the limit: the process ends without it.
    StillRunning,
}

/// At the end of the process (the platform layer's exit path, from any thread): the drawing job,
/// if one is posted, is finished before the device and the command stream go. One that has not
/// started is dropped unrun; a running one is waited for up to `limit`, the kernel and device
/// locks this thread holds given back meanwhile (taken again after a join, not after the limit),
/// so the process never hangs at exit on a job that cannot end. Never runs game code here.
pub fn finish_draw_at_exit(limit: Duration) -> DrawAtExit {
    if on_draw_helper() {
        return DrawAtExit::StillRunning;
    }
    let Some(d) = DRAW.get() else {
        return DrawAtExit::None;
    };
    let mut s = guard(&d.state);
    if !s.posted {
        return DrawAtExit::None;
    }
    // Not taken by the helper yet (stepped threads, or real ones before it woke): never run.
    if s.job.is_some() {
        s.job = None;
        s.posted = false;
        return DrawAtExit::Dropped;
    }
    if s.finished {
        s.posted = false;
        s.panic = None;
        return DrawAtExit::Joined;
    }
    drop(s);
    // The ending thread gives back the kernel and device locks it holds while it waits (main ends
    // the run inside its frame, holding the kernel lock), and does not count as running game code,
    // as [`wait_draw`] does: the job's calls take those locks.
    // SAFETY: the run's world is leaked at `start` and lives for good; the helper keeps its address.
    let world: Option<&'static World> = d.world.map(|w| unsafe { &*(w as *const World) });
    let held = world.map(|w| (w.kernel.release_all(), w.device.release_all()));
    let counted = world.is_some_and(World::leave_guest);
    let until = std::time::Instant::now() + limit;
    let found = {
        let mut s = guard(&d.state);
        loop {
            if s.finished {
                s.posted = false;
                s.panic = None;
                break DrawAtExit::Joined;
            }
            let now = std::time::Instant::now();
            if now >= until {
                break DrawAtExit::StillRunning;
            }
            s = wait_for(&d.done, s, until - now);
        }
    };
    // Taken again only after a join: a job still running may hold them, and the process is ending.
    if let (Some(world), DrawAtExit::Joined) = (world, found) {
        if counted {
            world.enter_guest();
        }
        let (kernel, device) = held.unwrap_or_default();
        world.device.take_again(world, device);
        world.kernel.take_again(world, kernel);
    }
    found
}

/// [`wait_draw`], then the job is joined (another may be posted) and its panic, if it had one, is
/// resumed here. False when none was posted.
pub fn join_draw(e: &Engine) -> bool {
    if !wait_draw(e) {
        return false;
    }
    let d = DRAW.get().expect("a job was posted");
    let panic = {
        let mut s = guard(&d.state);
        s.posted = false;
        s.panic.take()
    };
    if let Some(payload) = panic {
        std::panic::resume_unwind(payload);
    }
    true
}

/// The drawing helper and its OS thread, with an engine made on this thread.
fn make_draw_helper(e: &mut Engine, world: Option<&'static World>) -> &'static DrawHelper {
    let d: &'static DrawHelper = Box::leak(Box::new(DrawHelper {
        state: Mutex::new(DrawState::default()),
        start: Condvar::new(),
        done: Condvar::new(),
        kernel: e.kernel.id(),
        world: world.map(|w| w as *const World as usize),
    }));
    let mut helper = match world {
        Some(world) => world.context(DRAW_ID, DRAW_INDEX),
        None => e.helper_context(),
    };
    // Its TLS block and stack for locals at its own fixed place outside the heap, as the pool's.
    helper.place_thread_memory(
        crate::mem::HELPER_AREA.start + DRAW_SLOT * crate::mem::HELPER_SLOT,
        crate::mem::HELPER_SLOT,
    );
    let engine = SendEngine(Box::new(helper));
    std::thread::Builder::new()
        .name("nv-draw".into())
        .stack_size(THREAD_STACK)
        .spawn(move || {
            qos::thread_started();
            run_draw_helper(engine, world, d)
        })
        .expect("the drawing helper's thread");
    d
}

/// The drawing helper's body: waits for each job, runs it on its engine, marks it finished.
fn run_draw_helper(engine: SendEngine, world: Option<&'static World>, d: &'static DrawHelper) {
    DRAW_HELPER.with(|h| h.set(true));
    let mut e = engine.0;
    loop {
        let (job, control_word) = {
            let mut s = guard(&d.state);
            while !(s.go && s.job.is_some()) {
                s = wait(&d.start, s);
            }
            (s.job.take().expect("checked above"), s.control_word)
        };
        if world.is_some() {
            sync_registered(&mut e);
        }
        // Both copies, as the pool's helpers take theirs ([`run_helper`]).
        crate::units::crt::set_x87_control_word(&mut e, control_word);
        if let Some(world) = world {
            world.enter_guest();
        }
        let mark = e.guest_stack_mark();
        let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(&mut e)));
        if let Some(world) = world {
            world.leave_guest();
        }
        if let Err(payload) = &out {
            if let Some(world) = world {
                draw_stopped(world, &e, &**payload);
            }
            // The stopped job's frames go: the next job starts at the same stack top.
            e.guest_stack_restore(mark);
            e.call_stack.clear();
            e.stack_frames.clear();
        }
        {
            let mut s = guard(&d.state);
            if let Err(payload) = out {
                s.panic = Some(payload);
            }
            s.finished = true;
            s.go = false;
        }
        d.done.notify_all();
    }
}

/// A stop in the drawing job (real threads) is the run's, as a game thread's is ([`run_thread`]):
/// named with `nv-draw` and the job's innermost functions, recorded for the main thread, and every
/// waiter woken, so a thread waiting on a lock the job held stops instead of waiting for ever.
fn draw_stopped(world: &'static World, e: &Engine, payload: &(dyn std::any::Any + Send)) {
    let text = payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default();
    let first = text.lines().next().unwrap_or("");
    let path: Vec<String> = e
        .call_stack
        .iter()
        .rev()
        .take(6)
        .map(|a| format!("{a:08x}"))
        .collect();
    let line = if path.is_empty() {
        format!("{first} (in the drawing helper nv-draw)")
    } else {
        format!(
            "{first} (in {}, in the drawing helper nv-draw)",
            path.join(" < ")
        )
    };
    eprintln!("real threads: {line}");
    world.kernel.lock(world);
    guard(&world.stopped).get_or_insert(line);
    world.any_stop.store(true, Ordering::SeqCst);
    world.wake_all_waiters();
    world.kernel.unlock();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args;

    /// `NV_HANG_DUMP`: unset, empty, `0` and `off` are off; a number is its seconds (at least 1); anything else 10 s.
    /// The watchdog dumps at `secs` and `2 * secs` without a frame, never before main's first frame.
    #[test]
    fn hang_dump_reads_its_seconds_and_dumps_twice() {
        assert_eq!(hang_secs(None), None);
        assert_eq!(hang_secs(Some("")), None);
        assert_eq!(hang_secs(Some("0")), None);
        assert_eq!(hang_secs(Some("off")), None);
        assert_eq!(hang_secs(Some("15")), Some(15));
        assert_eq!(hang_secs(Some(" 7 ")), Some(7));
        assert_eq!(hang_secs(Some("1")), Some(1));
        assert_eq!(hang_secs(Some("yes")), Some(10));
        let due: Vec<u64> = (1..=40).filter(|&s| hang_dump_due(5, s, 10)).collect();
        assert_eq!(due, [10, 20]);
        assert!(!hang_dump_due(0, 10, 10), "no dump before the first frame");
    }

    /// A device function's slot is its byte offset into the ranges laid end to end: every address
    /// of each range has its own slot, the second range's follow the first's, and an address
    /// outside them (just before, at an end, between) has none.
    #[test]
    fn device_slots_number_the_ranges_end_to_end() {
        let ranges = [0x1000..0x1010, 0x2000..0x2008];
        assert_eq!(device_slot_in(&ranges, 0x1000), Some(0));
        assert_eq!(device_slot_in(&ranges, 0x100f), Some(15));
        assert_eq!(device_slot_in(&ranges, 0x2000), Some(16));
        assert_eq!(device_slot_in(&ranges, 0x2007), Some(23));
        for outside in [0x0fff, 0x1010, 0x1fff, 0x2008, 0] {
            assert_eq!(device_slot_in(&ranges, outside), None, "{outside:#x}");
        }
        let all: std::collections::BTreeSet<usize> = ranges
            .iter()
            .flat_map(|r| r.clone())
            .filter_map(|a| device_slot_in(&ranges, a))
            .collect();
        assert_eq!(all.len(), 24);
        assert_eq!(device_slot_in(&[], 0x1000), None);
    }

    /// Without the layer's ranges (this crate's tests) a device function is found by its address,
    /// and a later registration at the same address replaces the earlier for both look-ups.
    #[test]
    fn locked_functions_are_found_by_address_without_the_layer() {
        fn one(_: &mut Engine, _: &[u32]) -> Ret {
            Ret {
                eax: 1,
                ..Ret::default()
            }
        }
        fn two(_: &mut Engine, _: &[u32]) -> Ret {
            Ret {
                eax: 2,
                ..Ret::default()
            }
        }
        let mut l = Locked::default();
        assert!(l.device(0x5000).is_none() && l.get(0x5000).is_none());
        l.insert(0x5000, one);
        let mut e = Engine::new();
        assert_eq!(l.device(0x5000).expect("found")(&mut e, &[]).u32(), 1);
        l.insert(0x5000, two);
        assert_eq!(l.device(0x5000).expect("found")(&mut e, &[]).u32(), 2);
        assert_eq!(l.get(0x5000).expect("found")(&mut e, &[]).u32(), 2);
        assert!(l.device(0x5004).is_none());
        // With device ranges: found by slot, each address its own, the latest registration kept,
        // and the same function as by address.
        let ranges = [0x5000..0x5100, 0x9000..0x9010];
        let mut l = Locked::default();
        l.insert_in(&ranges, 0x5004, one);
        l.insert_in(&ranges, 0x9008, two);
        let call = |f: Option<AbiFn>, e: &mut Engine| f.expect("found")(e, &[]).u32();
        assert_eq!(call(l.device_in(&ranges, 0x5004), &mut e), 1);
        assert_eq!(call(l.device_in(&ranges, 0x9008), &mut e), 2);
        assert!(l.device_in(&ranges, 0x5008).is_none(), "not registered");
        assert!(l.device_in(&ranges, 0x9004).is_none(), "not registered");
        l.insert_in(&ranges, 0x5004, two);
        assert_eq!(call(l.device_in(&ranges, 0x5004), &mut e), 2);
        assert_eq!(call(l.get(0x5004), &mut e), 2);
        assert_eq!(
            call(l.clone().device_in(&ranges, 0x9008), &mut e),
            2,
            "a thread's copy"
        );
    }

    /// Import slots of a test engine, by name (the order of `units::platform::imports`).
    pub(super) fn engine_with_imports() -> (Engine, impl Fn(&str) -> u32) {
        let mut e = Engine::new();
        let names: Vec<&'static str> = crate::units::platform::imports()
            .iter()
            .map(|(_, n, _)| *n)
            .collect();
        let slots: Vec<(u32, &'static str)> = names
            .iter()
            .enumerate()
            .map(|(i, n)| (0x00fd_f000 + 4 * i as u32, *n))
            .collect();
        e.mem.map(0x00fd_f000, 0x2000);
        let imports: Vec<crate::exe::Import> = crate::units::platform::imports()
            .iter()
            .enumerate()
            .map(|(i, (dll, name, _))| crate::exe::Import {
                dll: dll.to_string(),
                name: name.to_string(),
                slot: 0x00fd_f000 + 4 * i as u32,
            })
            .collect();
        e.register_imports(&imports);
        e.start_real_clock();
        let slot = move |name: &str| {
            slots
                .iter()
                .find(|(_, n)| *n == name)
                .unwrap_or_else(|| panic!("no import {name}"))
                .0
        };
        (e, slot)
    }

    /// A game thread's start: `count` (word at +0) increments of the word at `param + 4` with
    /// `InterlockedIncrement` and `count` plain increments under the critical section at
    /// `param + 0x60` (its 24 bytes clear of the other words), the word at `param + 0x40`; then it
    /// ends with the thread's id.
    fn worker(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        let n = e.mem.u32(p);
        let inc = e.mem.u32(p + 0x10);
        let enter = e.mem.u32(p + 0x14);
        let leave = e.mem.u32(p + 0x18);
        let id = e.mem.u32(p + 0x1c);
        for _ in 0..n {
            e.call(inc, &args![p + 4]);
            e.call(enter, &args![p + 0x60]);
            let v = e.mem.u32(p + 0x40);
            std::hint::black_box(());
            e.mem.set_u32(p + 0x40, v + 1);
            e.call(leave, &args![p + 0x60]);
        }
        Ret {
            eax: e.call(id, &[]).eax,
            ..Ret::default()
        }
    }

    /// Real threads count with real atomics and real critical sections: four threads, each 20000
    /// increments of each kind, lose none; the main thread waits on their handles for real.
    #[test]
    fn real_threads_count_without_losing_increments() {
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        e.mem.map(0x0040_0000, 0x1000);
        e.register(0x0040_0000, worker);
        let p = e.mem.alloc(0x100);
        e.mem.set_u32(p, 20_000);
        e.mem.set_u32(p + 0x10, slot("InterlockedIncrement"));
        e.mem.set_u32(p + 0x14, slot("EnterCriticalSection"));
        e.mem.set_u32(p + 0x18, slot("LeaveCriticalSection"));
        e.mem.set_u32(p + 0x1c, slot("GetCurrentThreadId"));
        let handles = e.mem.alloc(16);
        for k in 0..4 {
            let h = e
                .call(
                    slot("CreateThread"),
                    &args![0u32, 0u32, 0x0040_0000u32, p, 0u32, 0u32],
                )
                .eax;
            assert_ne!(h, 0);
            e.mem.set_u32(handles + 4 * k, h);
        }
        let waited = e
            .call(
                slot("WaitForMultipleObjects"),
                &args![4u32, handles, 1u32, 0xffff_ffffu32],
            )
            .eax;
        assert_eq!(waited, 0, "every thread ended");
        assert_eq!(e.mem.u32(p + 4), 80_000, "interlocked increments");
        assert_eq!(e.mem.u32(p + 0x40), 80_000, "increments under the section");
        let code = e.mem.alloc(4);
        let h = e.mem.u32(handles + 8);
        e.call(slot("GetExitCodeThread"), &args![h, code]);
        assert_eq!(e.mem.u32(code), 4, "the third thread made is id 4");
    }

    /// Events and semaphores block for real: a thread waits on an event the main thread sets,
    /// then releases a semaphore main waits on.
    #[test]
    fn real_waits_block_until_signalled() {
        fn ping(e: &mut Engine, a: &[u32]) -> Ret {
            let p = a[0];
            let (wait, release) = (e.mem.u32(p), e.mem.u32(p + 4));
            let (event, semaphore) = (e.mem.u32(p + 8), e.mem.u32(p + 12));
            e.call(wait, &args![event, 0xffff_ffffu32]);
            e.mem.set_u32(p + 16, 0x5a5a);
            e.call(release, &args![semaphore, 1u32, 0u32]);
            Ret::default()
        }
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        e.register(0x0040_1000, ping);
        let p = e.mem.alloc(0x20);
        let event = e
            .call(slot("CreateEventA"), &args![0u32, 0u32, 0u32, 0u32])
            .eax;
        let semaphore = e
            .call(slot("CreateSemaphoreA"), &args![0u32, 0u32, 1u32, 0u32])
            .eax;
        e.mem.set_u32(p, slot("WaitForSingleObject"));
        e.mem.set_u32(p + 4, slot("ReleaseSemaphore"));
        e.mem.set_u32(p + 8, event);
        e.mem.set_u32(p + 12, semaphore);
        e.call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_1000u32, p, 0u32, 0u32],
        );
        // The thread is blocked on the event: a timed wait on the semaphore times out.
        let wait = slot("WaitForSingleObject");
        assert_eq!(e.call(wait, &args![semaphore, 20u32]).eax, 0x102);
        assert_eq!(e.mem.u32(p + 16), 0);
        e.call(slot("SetEvent"), &args![event]);
        assert_eq!(e.call(wait, &args![semaphore, 0xffff_ffffu32]).eax, 0);
        assert_eq!(e.mem.u32(p + 16), 0x5a5a);
    }

    /// Work outside the kernel lock: another thread takes the lock while it runs, and the holds
    /// come back after it (also after a panic); with the device lock held it stays held.
    #[test]
    fn work_without_the_kernel_lock_lets_others_take_it() {
        let (mut e, _) = engine_with_imports();
        start(&mut e).expect("real threads on");
        let world = e.real.as_ref().expect("real threads").world;
        world.kernel.lock(world);
        assert_eq!(world.kernel.depth.load(Ordering::Relaxed), 2);
        let other = without_kernel_lock(&e, || {
            assert!(!world.kernel.held_here());
            std::thread::spawn(move || {
                world.kernel.lock(world);
                world.kernel.unlock();
                true
            })
            .join()
            .expect("the other thread")
        });
        assert!(other, "another thread took the kernel lock meanwhile");
        assert!(world.kernel.held_here());
        assert_eq!(world.kernel.depth.load(Ordering::Relaxed), 2);
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            without_kernel_lock(&e, || panic!("in the work"))
        }));
        assert!(caught.is_err());
        assert!(world.kernel.held_here(), "taken back after a panic");
        assert_eq!(world.kernel.depth.load(Ordering::Relaxed), 2);
        world.device.lock(world);
        without_kernel_lock(&e, || {
            assert!(world.kernel.held_here(), "kept under the device lock")
        });
        world.device.unlock();
        world.kernel.unlock();
    }

    /// Each thread has its own TLS values, thread id and last error; the heap serves every thread.
    #[test]
    fn per_thread_state_stays_per_thread() {
        fn own(e: &mut Engine, a: &[u32]) -> Ret {
            let p = a[0];
            let (get, set) = (e.mem.u32(p), e.mem.u32(p + 4));
            let (id, set_error, get_error) =
                (e.mem.u32(p + 8), e.mem.u32(p + 12), e.mem.u32(p + 16));
            let me = e.call(id, &[]).eax;
            e.call(set, &args![3u32, me * 100]);
            e.call(set_error, &args![me]);
            for _ in 0..1000 {
                let b = e.mem.alloc(24);
                e.mem.set_u32(b, me);
                std::hint::black_box(e.mem.u32(b));
                e.mem.free(b);
            }
            let ok = e.call(get, &args![3u32]).eax == me * 100 && e.call(get_error, &[]).eax == me;
            Ret {
                eax: u32::from(ok),
                ..Ret::default()
            }
        }
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        e.register(0x0040_2000, own);
        let p = e.mem.alloc(0x20);
        for (k, name) in [
            "TlsGetValue",
            "TlsSetValue",
            "GetCurrentThreadId",
            "SetLastError",
            "GetLastError",
        ]
        .iter()
        .enumerate()
        {
            e.mem.set_u32(p + 4 * k as u32, slot(name));
        }
        let handles = e.mem.alloc(32);
        for k in 0..8 {
            let h = e
                .call(
                    slot("CreateThread"),
                    &args![0u32, 0u32, 0x0040_2000u32, p, 0u32, 0u32],
                )
                .eax;
            e.mem.set_u32(handles + 4 * k, h);
        }
        e.call(
            slot("WaitForMultipleObjects"),
            &args![8u32, handles, 1u32, 0xffff_ffffu32],
        );
        let code = e.mem.alloc(4);
        for k in 0..8 {
            let h = e.mem.u32(handles + 4 * k);
            e.call(slot("GetExitCodeThread"), &args![h, code]);
            assert_eq!(e.mem.u32(code), 1, "thread {k} kept its own values");
        }
        assert_eq!(e.call(slot("GetCurrentThreadId"), &[]).eax, MAIN_THREAD_ID);
    }

    /// A thread-local storage index freed and handed out again reads 0 on every thread, as on
    /// Windows: a lock-free map keeps each thread's accessor in its own index, so after a map is
    /// destroyed the next map that gets the index must not find the old map's freed accessor (the
    /// save-load stop of 2026-11-07: main walked the path manager's request map with a freed
    /// accessor whose block then held another map).
    #[test]
    fn a_freed_tls_index_reads_0_on_every_thread_when_handed_out_again() {
        /// A game thread: sets its value at the index (word +0) to 0x7777, signals the event at +4,
        /// waits for the event at +8, then stores what the index reads at +12.
        fn keeper(e: &mut Engine, a: &[u32]) -> Ret {
            let p = a[0];
            let call = |e: &mut Engine, at: u32| e.mem.u32(p + at);
            let (get, set, signal, wait) = (call(e, 16), call(e, 20), call(e, 24), call(e, 28));
            let index = e.mem.u32(p);
            e.call(set, &args![index, 0x7777u32]);
            e.call(signal, &args![e.mem.u32(p + 4)]);
            e.call(wait, &args![e.mem.u32(p + 8), 0xffff_ffffu32]);
            let now = e.call(get, &args![index]).eax;
            e.mem.set_u32(p + 12, now);
            Ret::default()
        }
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        e.register(0x0040_5000, keeper);
        let index = e.call(slot("TlsAlloc"), &[]).eax;
        e.call(slot("TlsSetValue"), &args![index, 0x1234u32]);
        let p = e.mem.alloc(0x20);
        e.mem.set_u32(p, index);
        for (at, mapped) in [(4u32, 0u32), (8, 0)] {
            let event = e
                .call(slot("CreateEventA"), &args![0u32, mapped, 0u32, 0u32])
                .eax;
            e.mem.set_u32(p + at, event);
        }
        for (at, name) in [
            (16u32, "TlsGetValue"),
            (20, "TlsSetValue"),
            (24, "SetEvent"),
            (28, "WaitForSingleObject"),
        ] {
            e.mem.set_u32(p + at, slot(name));
        }
        let h = e
            .call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0040_5000u32, p, 0u32, 0u32],
            )
            .eax;
        let set = e.mem.u32(p + 4);
        e.call(slot("WaitForSingleObject"), &args![set, 0xffff_ffffu32]);
        // The map goes and the next one gets the same index.
        e.call(slot("TlsFree"), &args![index]);
        assert_eq!(e.call(slot("TlsAlloc"), &[]).eax, index);
        assert_eq!(e.call(slot("TlsGetValue"), &args![index]).eax, 0, "main");
        e.call(slot("SetEvent"), &args![e.mem.u32(p + 8)]);
        e.call(slot("WaitForSingleObject"), &args![h, 0xffff_ffffu32]);
        assert_eq!(e.mem.u32(p + 12), 0, "the game thread");
        // A value set after the new allocation reads back.
        e.call(slot("TlsSetValue"), &args![index, 0x5678u32]);
        assert_eq!(e.call(slot("TlsGetValue"), &args![index]).eax, 0x5678);
    }

    /// With real threads the freed-block check still names who allocated and freed a block, and
    /// on which game thread: a game thread frees a block main allocated.
    #[test]
    fn the_freed_block_check_names_the_thread_that_freed_a_block() {
        fn free_it(e: &mut Engine, a: &[u32]) -> Ret {
            e.mem.set_check_frame(0x0040_6000, 0);
            e.mem.note_path(&[0x0040_6100, 0x0040_6000]);
            e.mem.free(a[0]);
            Ret::default()
        }
        let (mut e, slot) = engine_with_imports();
        e.mem.enable_freed_check(false);
        start(&mut e).expect("real threads with the block check");
        e.register(0x0040_6000, free_it);
        e.mem.set_check_frame(0x0040_7000, 0);
        let block = e.mem.alloc(0x40);
        let h = e
            .call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0040_6000u32, block, 0u32, 0u32],
            )
            .eax;
        e.call(slot("WaitForSingleObject"), &args![h, 0xffff_ffffu32]);
        let info = e
            .mem
            .freed_block_info(block)
            .expect("the block waits, freed");
        assert!(
            info.contains("allocated while 00407000 ran") && info.contains("freed while 00406000"),
            "{info}"
        );
        assert!(
            info.contains("allocated on game thread 1, freed on game thread 2"),
            "{info}"
        );
        // A pointer read from it leads to unmapped memory, named for the block.
        let stale = e.mem.u32(block);
        let stop = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| e.mem.u32(stale)));
        let text = stop
            .err()
            .and_then(|p| p.downcast_ref::<String>().cloned())
            .unwrap_or_default();
        assert!(
            text.contains(&format!("the freed block {block:08x}")),
            "{text}"
        );
    }

    /// `SuspendThread` parks a running game thread at its next platform call, wait or sleep, and
    /// `ResumeThread` lets it go on (the game suspends its task threads to end them at quit).
    #[test]
    fn a_suspended_thread_parks_until_resumed() {
        /// Counts the word at +4 up, sleeping 0 ms each time, until the word at +8 is set.
        fn counter(e: &mut Engine, a: &[u32]) -> Ret {
            let p = a[0];
            let sleep = e.mem.u32(p);
            while e.mem.u32(p + 8) == 0 {
                let n = e.mem.u32(p + 4);
                e.mem.set_u32(p + 4, n + 1);
                e.call(sleep, &args![0u32]);
            }
            Ret::default()
        }
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        // As the host's first frame: the kernel lock the start took goes back.
        ctx(&e).frame_begins(false);
        e.register(0x0040_8000, counter);
        let p = e.mem.alloc(0x10);
        e.mem.set_u32(p, slot("Sleep"));
        let h = e
            .call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0040_8000u32, p, 0u32, 0u32],
            )
            .eax;
        while e.mem.u32(p + 4) < 100 {
            std::thread::yield_now();
        }
        assert_eq!(e.call(slot("SuspendThread"), &args![h]).eax, 0);
        // It parks at its next sleep: wait for that, not for a time.
        let world = ctx(&e).world;
        let since = std::time::Instant::now();
        while world.parked.load(Ordering::SeqCst) == 0 {
            assert!(
                since.elapsed() < Duration::from_secs(10),
                "the thread never parked"
            );
            std::thread::yield_now();
        }
        let parked = e.mem.u32(p + 4);
        std::thread::sleep(Duration::from_millis(30));
        assert_eq!(
            e.mem.u32(p + 4),
            parked,
            "a suspended thread runs no game code"
        );
        assert_eq!(e.call(slot("ResumeThread"), &args![h]).eax, 1);
        while e.mem.u32(p + 4) <= parked {
            std::thread::yield_now();
        }
        e.mem.set_u32(p + 8, 1);
        let wait = slot("WaitForSingleObject");
        assert_eq!(e.call(wait, &args![h, 0xffff_ffffu32]).eax, 0);
    }

    /// A game thread that stops while it holds a critical section ends the main thread's wait for
    /// that section with the stop, instead of leaving it waiting for good.
    #[test]
    fn a_stop_holding_a_section_ends_mains_wait_for_it() {
        /// Enters the section at +0x40, sets the word at +4, sleeps 30 ms, then calls an address
        /// nothing is registered at (a stop).
        fn holder(e: &mut Engine, a: &[u32]) -> Ret {
            let p = a[0];
            let (enter, sleep) = (e.mem.u32(p + 8), e.mem.u32(p + 12));
            e.call(enter, &args![p + 0x40]);
            e.mem.set_u32(p + 4, 1);
            e.call(sleep, &args![30u32]);
            e.call(0x0040_9990, &[]);
            Ret::default()
        }
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        e.register(0x0040_9000, holder);
        let p = e.mem.alloc(0x80);
        e.mem.set_u32(p + 8, slot("EnterCriticalSection"));
        e.mem.set_u32(p + 12, slot("Sleep"));
        e.call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_9000u32, p, 0u32, 0u32],
        );
        while e.mem.u32(p + 4) == 0 {
            std::thread::yield_now();
        }
        let enter = slot("EnterCriticalSection");
        let stop = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            e.call(enter, &args![p + 0x40]);
        }));
        let text = stop
            .err()
            .and_then(|p| p.downcast_ref::<String>().cloned())
            .unwrap_or_default();
        assert!(
            text.contains("open function 00409990") && text.contains("in game thread 2"),
            "{text}"
        );
    }

    /// `NV_LOCK_STATS`' sums: time, count and longest since the last take, then a new start.
    #[test]
    fn wait_sums_add_up_and_start_again() {
        let s = WaitSum::default();
        s.add(Duration::from_micros(30));
        s.add(Duration::from_micros(500));
        assert_eq!(s.take(), (530, 2, 500));
        assert_eq!(s.take(), (0, 0, 0));
    }

    /// Fiber-local storage is per thread off the kernel lock, as TLS is: a game thread starts with
    /// none of main's values, keeps its own, and an index freed and handed out again reads 0.
    #[test]
    fn fiber_local_values_are_per_thread() {
        use crate::units::platform::loader::KERNEL32_MODULE;
        /// Stores what the index (+0) reads at +4, sets 0x22, stores what it reads then at +8.
        fn own(e: &mut Engine, a: &[u32]) -> Ret {
            let p = a[0];
            let (index, get, set) = (e.mem.u32(p), e.mem.u32(p + 12), e.mem.u32(p + 16));
            let before = e.call(get, &args![index]).eax;
            e.mem.set_u32(p + 4, before);
            e.call(set, &args![index, 0x22u32]);
            let after = e.call(get, &args![index]).eax;
            e.mem.set_u32(p + 8, after);
            Ret::default()
        }
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        e.register(0x0040_b000, own);
        let names = e.mem.alloc(0x40);
        let proc = |e: &mut Engine, name: &str| {
            e.mem.write(names, name.as_bytes());
            e.mem.set_u8(names + name.len() as u32, 0);
            e.call(slot("GetProcAddress"), &args![KERNEL32_MODULE, names])
                .eax
        };
        let (alloc, get, set, free) = (
            proc(&mut e, "FlsAlloc"),
            proc(&mut e, "FlsGetValue"),
            proc(&mut e, "FlsSetValue"),
            proc(&mut e, "FlsFree"),
        );
        let index = e.call(alloc, &args![0u32]).eax;
        assert_eq!(e.call(set, &args![index, 0x11u32]).eax, 1);
        let p = e.mem.alloc(0x20);
        e.mem.set_u32(p, index);
        e.mem.set_u32(p + 12, get);
        e.mem.set_u32(p + 16, set);
        let h = e
            .call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0040_b000u32, p, 0u32, 0u32],
            )
            .eax;
        e.call(slot("WaitForSingleObject"), &args![h, 0xffff_ffffu32]);
        assert_eq!(
            (e.mem.u32(p + 4), e.mem.u32(p + 8)),
            (0, 0x22),
            "the thread's own"
        );
        assert_eq!(e.call(get, &args![index]).eax, 0x11, "main's own");
        e.call(free, &args![index]);
        assert_eq!(
            e.call(set, &args![index, 5u32]).eax,
            0,
            "a freed index takes nothing"
        );
        assert_eq!(e.call(alloc, &args![0u32]).eax, index);
        assert_eq!(e.call(get, &args![index]).eax, 0, "handed out again: 0");
    }

    /// A thread blocked on one event wakes when that event is set, not when others change (as
    /// Windows wakes it; every change woke every waiter before, a storm of wakes and kernel lock
    /// takes with the game's task threads, about 12 cores busy in Goodsprings).
    #[test]
    fn a_waiter_wakes_only_for_its_own_object() {
        /// Waits on the event at +0, then stores 1 at +4.
        fn waits(e: &mut Engine, a: &[u32]) -> Ret {
            let p = a[0];
            let wait = e.mem.u32(p + 8);
            e.call(wait, &args![e.mem.u32(p), 0xffff_ffffu32]);
            e.mem.set_u32(p + 4, 1);
            Ret::default()
        }
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        ctx(&e).frame_begins(false);
        e.register(0x0040_c000, waits);
        let create = slot("CreateEventA");
        let (mine, other) = (
            e.call(create, &args![0u32, 0u32, 0u32, 0u32]).eax,
            e.call(create, &args![0u32, 0u32, 0u32, 0u32]).eax,
        );
        let p = e.mem.alloc(0x10);
        e.mem.set_u32(p, mine);
        e.mem.set_u32(p + 8, slot("WaitForSingleObject"));
        let h = e
            .call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0040_c000u32, p, 0u32, 0u32],
            )
            .eax;
        let world = ctx(&e).world;
        let since = std::time::Instant::now();
        // Listed on the kernel lock's path, or queued on the event ([`sync`]).
        let waiting = |world: &World| {
            !guard(&world.waiters).is_empty()
                || world.sync_object(mine).is_some_and(|o| o.queued() > 0)
        };
        while !waiting(world) {
            assert!(
                since.elapsed() < Duration::from_secs(10),
                "the thread never waited"
            );
            std::thread::yield_now();
        }
        let before = world.wakes.load(Ordering::SeqCst);
        let (set, reset) = (slot("SetEvent"), slot("ResetEvent"));
        for _ in 0..1000 {
            e.call(set, &args![other]);
            e.call(reset, &args![other]);
        }
        std::thread::sleep(Duration::from_millis(20));
        assert_eq!(e.mem.u32(p + 4), 0, "still waiting");
        let woken = world.wakes.load(Ordering::SeqCst) - before;
        assert!(woken <= 2, "woke {woken} times for another event's changes");
        e.call(set, &args![mine]);
        assert_eq!(
            e.call(slot("WaitForSingleObject"), &args![h, 0xffff_ffffu32])
                .eax,
            0
        );
        assert_eq!(e.mem.u32(p + 4), 1);
    }

    /// The brief watch before a park: a flag set by another thread within it is seen, one never
    /// set is not (after about the watch), and a zero timeout does not watch.
    #[test]
    fn a_wait_watches_briefly_before_it_parks() {
        let flag = std::sync::Arc::new(AtomicBool::new(false));
        let started = std::time::Instant::now();
        assert!(!watch_briefly(&flag, None));
        assert!(started.elapsed() >= wait_spin());
        assert!(!watch_briefly(&flag, Some(Duration::ZERO)));
        let setter = {
            let flag = std::sync::Arc::clone(&flag);
            std::thread::spawn(move || flag.store(true, Ordering::Release))
        };
        // Watched until set, however long the setter takes to start.
        while !watch_briefly(&flag, None) {}
        setter.join().unwrap();
        assert!(watch_briefly(&flag, None));
    }

    /// A wait that should have ended but timed out (a lost wake) shows as `WAIT_TIMEOUT` after
    /// this long in the stress tests below, not as a hang.
    const STRESS_TIMEOUT_MS: u32 = 10_000;

    /// Lost wakes: 100,000 round trips of two auto-reset events between the main thread and a
    /// game thread, every wait with a timeout. Each side sets the other's event and waits for its
    /// own, so every round needs both wakes; one lost shows as a timed-out wait.
    #[test]
    fn event_ping_pong_loses_no_wake() {
        const ROUNDS: u32 = 100_000;
        /// The block at `a[0]`: +0 ping, +4 pong, +8 `WaitForSingleObject`, +0xc `SetEvent`;
        /// it writes +0x10 rounds done and +0x14 timed-out waits.
        fn pong(e: &mut Engine, a: &[u32]) -> Ret {
            let p = a[0];
            let (ping, pong) = (e.mem.u32(p), e.mem.u32(p + 4));
            let (wait, set) = (e.mem.u32(p + 8), e.mem.u32(p + 0xc));
            let mut done = 0;
            for _ in 0..ROUNDS {
                if e.call(wait, &args![ping, STRESS_TIMEOUT_MS]).eax != 0 {
                    e.mem.set_u32(p + 0x14, 1);
                    break;
                }
                done += 1;
                e.call(set, &args![pong]);
            }
            e.mem.set_u32(p + 0x10, done);
            Ret::default()
        }
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        ctx(&e).frame_begins(false);
        e.register(0x0040_d000, pong);
        let create = slot("CreateEventA");
        // Auto-reset, not set.
        let ping = e.call(create, &args![0u32, 0u32, 0u32, 0u32]).eax;
        let pong_event = e.call(create, &args![0u32, 0u32, 0u32, 0u32]).eax;
        let (wait, set) = (slot("WaitForSingleObject"), slot("SetEvent"));
        let p = e.mem.alloc(0x20);
        for (at, word) in [(0, ping), (4, pong_event), (8, wait), (0xc, set)] {
            e.mem.set_u32(p + at, word);
        }
        let h = e
            .call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0040_d000u32, p, 0u32, 0u32],
            )
            .eax;
        let world = ctx(&e).world;
        let before = world.wakes.load(Ordering::SeqCst);
        for round in 0..ROUNDS {
            e.call(set, &args![ping]);
            let got = e.call(wait, &args![pong_event, STRESS_TIMEOUT_MS]).eax;
            assert_eq!(got, 0, "round {round}: no pong (a lost wake)");
        }
        assert_eq!(e.call(wait, &args![h, STRESS_TIMEOUT_MS]).eax, 0);
        assert_eq!(e.mem.u32(p + 0x14), 0, "the game thread's wait timed out");
        assert_eq!(e.mem.u32(p + 0x10), ROUNDS);
        // The waits blocked (parked and were woken), so the wakes were exercised.
        let blocked = world.wakes.load(Ordering::SeqCst) - before;
        eprintln!("event ping-pong: {blocked} waits blocked in {ROUNDS} rounds");
        assert!(
            blocked > u64::from(ROUNDS) / 10,
            "only {blocked} waits blocked"
        );
    }

    /// Four game threads taking units from one semaphore, each wait with the block's timeout
    /// (`STRESS_TIMEOUT_MS` or a short one to retry). The block at `a[0]`: +0 the semaphore, +4
    /// `WaitForSingleObject`, +8 `InterlockedIncrement`, +0xc the timeout, +0x10 the units it
    /// takes, +0x14 the shared count of units taken; it writes +0x18 its long waits timed out
    /// and +0x1c its short ones.
    fn semaphore_taker(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        let (sem, wait, increment) = (e.mem.u32(p), e.mem.u32(p + 4), e.mem.u32(p + 8));
        let (timeout, quota, count) =
            (e.mem.u32(p + 0xc), e.mem.u32(p + 0x10), e.mem.u32(p + 0x14));
        let (mut taken, mut short) = (0, 0);
        while taken < quota {
            if e.call(wait, &args![sem, timeout]).eax == 0 {
                taken += 1;
                e.call(increment, &args![count]);
            } else if timeout < STRESS_TIMEOUT_MS {
                short += 1;
            } else {
                e.mem.set_u32(p + 0x18, 1);
                break;
            }
        }
        e.mem.set_u32(p + 0x1c, short);
        Ret::default()
    }

    /// Starts four [`semaphore_taker`]s on a new semaphore, `quota` units each, with `timeouts`;
    /// answers the semaphore, the shared count's address, the threads' blocks and handles.
    fn semaphore_takers(
        e: &mut Engine,
        slot: &impl Fn(&str) -> u32,
        quota: u32,
        timeouts: [u32; 4],
    ) -> (u32, u32, Vec<(u32, u32)>) {
        e.register(0x0040_e000, semaphore_taker);
        let sem = e
            .call(
                slot("CreateSemaphoreA"),
                &args![0u32, 0u32, 0x7fff_ffffu32, 0u32],
            )
            .eax;
        let count = e.mem.alloc(4);
        let threads = timeouts
            .iter()
            .map(|&timeout| {
                let p = e.mem.alloc(0x20);
                let words = [
                    sem,
                    slot("WaitForSingleObject"),
                    slot("InterlockedIncrement"),
                    timeout,
                    quota,
                    count,
                ];
                for (i, word) in words.into_iter().enumerate() {
                    e.mem.set_u32(p + 4 * i as u32, word);
                }
                let h = e
                    .call(
                        slot("CreateThread"),
                        &args![0u32, 0u32, 0x0040_e000u32, p, 0u32, 0u32],
                    )
                    .eax;
                (p, h)
            })
            .collect();
        (sem, count, threads)
    }

    /// The shared count at `a`, as the other threads left it.
    fn shared_count(e: &Engine, a: u32) -> u32 {
        e.mem
            .atomic_u32(a)
            .expect("an aligned word")
            .load(Ordering::SeqCst)
    }

    /// Lost wakes with several waiters: the main thread releases one or two units at a time to
    /// four game threads waiting on one semaphore, and each time waits until they are taken. A
    /// release that wakes nobody leaves its unit untaken (and a waiter's long wait times out).
    #[test]
    fn a_semaphore_with_several_waiters_loses_no_wake() {
        const EACH: u32 = 5_000;
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        ctx(&e).frame_begins(false);
        let (sem, count, threads) = semaphore_takers(&mut e, &slot, EACH, [STRESS_TIMEOUT_MS; 4]);
        let release = slot("ReleaseSemaphore");
        let mut released = 0;
        while released < 4 * EACH {
            let units = (if released % 3 == 0 { 2 } else { 1 }).min(4 * EACH - released);
            e.call(release, &args![sem, units, 0u32]);
            released += units;
            let since = std::time::Instant::now();
            while shared_count(&e, count) < released {
                assert!(
                    since.elapsed() < Duration::from_millis(STRESS_TIMEOUT_MS.into()),
                    "unit {released} never taken (a lost wake)"
                );
                std::thread::yield_now();
            }
        }
        let wait = slot("WaitForSingleObject");
        for (p, h) in threads {
            assert_eq!(e.call(wait, &args![h, STRESS_TIMEOUT_MS]).eax, 0);
            assert_eq!(e.mem.u32(p + 0x18), 0, "a long wait timed out");
        }
        assert_eq!(shared_count(&e, count), 4 * EACH);
        assert_eq!(
            e.call(wait, &args![sem, 0u32]).eax,
            0x102,
            "a unit left over"
        );
    }

    /// Set by [`busy_under_the_lock`] once it runs (under the kernel lock).
    static BUSY_STARTED: AtomicBool = AtomicBool::new(false);
    /// The two holder tests one at a time (they share the flag above and the hitch log's holder slots).
    static HOLDER_TESTS: Mutex<()> = Mutex::new(());

    /// A platform function that works 250 ms under the kernel lock (the holder test's stand-in for a long call).
    fn busy_under_the_lock(_: &mut Engine, _: &[u32]) -> Ret {
        BUSY_STARTED.store(true, Ordering::SeqCst);
        let t = std::time::Instant::now();
        let mut x = 0u64;
        while t.elapsed() < Duration::from_millis(250) {
            x = std::hint::black_box(x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1));
        }
        Ret::default()
    }

    /// Set by the holder tests once main's own locked call is done: until then their game thread takes the kernel
    /// lock no more (its exit would take it while main still waits, a second hold) and stays alive (main reads its
    /// processor clock after the wait).
    static MAIN_DONE: AtomicBool = AtomicBool::new(false);

    /// The holder test's game thread: calls the platform function whose slot is its parameter, then (without the
    /// lock) waits for main to have had its turn before it ends.
    fn calls_the_busy_function(e: &mut Engine, a: &[u32]) -> Ret {
        e.call(a[0], &args![0u32]);
        while !MAIN_DONE.load(Ordering::SeqCst) {
            std::thread::yield_now();
        }
        Ret::default()
    }

    /// Main's wait for the kernel lock names its holder: the game thread, the platform function it held the lock
    /// in (by its import name), main's wait, and (where the system tells it) that the holder was working: its
    /// processor time over the measured part of the wait is most of it.
    #[test]
    fn main_s_long_wait_for_the_kernel_lock_names_the_holder() {
        let _one = guard(&HOLDER_TESTS);
        let (mut e, slot) = engine_with_imports();
        let busy = slot("D3DPERF_SetOptions");
        e.register(busy, busy_under_the_lock);
        e.register(0x0040_f000, calls_the_busy_function);
        start(&mut e).expect("real threads on");
        ctx(&e).frame_begins(false);
        BUSY_STARTED.store(false, Ordering::SeqCst);
        MAIN_DONE.store(false, Ordering::SeqCst);
        let h = e
            .call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0040_f000u32, busy, 0u32, 0u32],
            )
            .eax;
        while !BUSY_STARTED.load(Ordering::SeqCst) {
            std::thread::yield_now();
        }
        let _ = crate::hitch::take_lock_holder(e.kernel.id());
        // A plain locked call: it waits for the busy thread's hold.
        e.call(slot("GetDoubleClickTime"), &args![]);
        MAIN_DONE.store(true, Ordering::SeqCst);
        let held = crate::hitch::take_lock_holder(e.kernel.id()).expect("a named holder");
        assert_eq!(held.call_name, "D3DPERF_SetOptions");
        assert_eq!(held.handoffs, 0, "one long hold: {held:?}");
        assert!(held.site.is_empty(), "in a platform call: {held:?}");
        assert_eq!(held.call, busy);
        assert_eq!(held.start, 0x0040_f000);
        assert_ne!(held.thread, 0, "a game thread, not main or the host");
        assert!(held.wait_ns >= 100_000_000, "{held:?}");
        assert!(held.measured_ns <= held.wait_ns, "{held:?}");
        if cfg!(any(windows, target_os = "linux")) {
            let cpu = held.cpu_ns.expect("the holder's processor time");
            assert!(
                cpu * 2 >= held.measured_ns,
                "working, not off the processor: {held:?}"
            );
        }
        assert_eq!(
            e.call(slot("WaitForSingleObject"), &args![h, STRESS_TIMEOUT_MS])
                .eax,
            0
        );
    }

    /// A platform function that gives the kernel lock back part way (as a decode outside the lock does), then works
    /// 250 ms under it again.
    fn busy_after_a_give_back(e: &mut Engine, a: &[u32]) -> Ret {
        without_kernel_lock(e, || ());
        busy_under_the_lock(e, a)
    }

    /// A holder that gave the kernel lock back and took it again inside its platform call is still named by that
    /// call (not "outside a platform call") when main waits for it afterwards.
    #[test]
    fn a_holder_that_gave_the_lock_back_part_way_is_named_by_its_call() {
        let _one = guard(&HOLDER_TESTS);
        let (mut e, slot) = engine_with_imports();
        let busy = slot("D3DPERF_SetOptions");
        e.register(busy, busy_after_a_give_back);
        e.register(0x0040_f000, calls_the_busy_function);
        start(&mut e).expect("real threads on");
        ctx(&e).frame_begins(false);
        BUSY_STARTED.store(false, Ordering::SeqCst);
        MAIN_DONE.store(false, Ordering::SeqCst);
        let h = e
            .call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0040_f000u32, busy, 0u32, 0u32],
            )
            .eax;
        while !BUSY_STARTED.load(Ordering::SeqCst) {
            std::thread::yield_now();
        }
        let _ = crate::hitch::take_lock_holder(e.kernel.id());
        e.call(slot("GetDoubleClickTime"), &args![]);
        MAIN_DONE.store(true, Ordering::SeqCst);
        let held = crate::hitch::take_lock_holder(e.kernel.id()).expect("a named holder");
        assert_eq!(held.call_name, "D3DPERF_SetOptions", "{held:?}");
        assert_eq!(held.call, busy);
        assert!(held.site.is_empty(), "in a platform call: {held:?}");
        assert_eq!(held.start, 0x0040_f000);
        assert_eq!(
            e.call(slot("WaitForSingleObject"), &args![h, STRESS_TIMEOUT_MS])
                .eax,
            0
        );
    }

    /// How long the section test's owner keeps working once main waits for the section.
    const SECTION_HOLD: Duration = Duration::from_millis(250);

    /// The section test's busy platform function, called with the section: works under the kernel lock until main
    /// is counted among the section's waiters (its word at +4, which main's wait raises only once it has started
    /// timing and read this thread's processor clock), then works on for [`SECTION_HOLD`] and until at least three
    /// quarters of that stretch was on the processor (where the system tells it; the clock the hitch log reads).
    /// So main waits that long, with its owner working, however late main came to the section or how busy the
    /// machine is: no race against a fixed stretch.
    fn busy_until_main_waits(e: &mut Engine, a: &[u32]) -> Ret {
        BUSY_STARTED.store(true, Ordering::SeqCst);
        let (run, me) = (ctx(e).world.run, ctx(e).id);
        let waiters = e.mem.atomic_u32(a[0] + 4).expect("the section's own words");
        let limit = Duration::from_millis(STRESS_TIMEOUT_MS.into());
        let t = std::time::Instant::now();
        let mut x = 0u64;
        let mut work = || {
            for _ in 0..1000 {
                x = std::hint::black_box(x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1));
            }
        };
        while waiters.load(Ordering::SeqCst) == 0 {
            assert!(t.elapsed() < limit, "main never waited for the section");
            work();
        }
        let (from, cpu_from) = (
            std::time::Instant::now(),
            crate::thread_cpu::cpu_ns(run, me),
        );
        loop {
            work();
            let held = from.elapsed();
            let worked = cpu_from
                .zip(crate::thread_cpu::cpu_ns(run, me))
                .map(|(before, now)| now.saturating_sub(before));
            let working = worked.map_or(true, |cpu| u128::from(cpu) * 4 >= held.as_nanos() * 3);
            // Past the limit it stops anyway: the test's assertions then say what was missing.
            if (held >= SECTION_HOLD && working) || t.elapsed() >= limit {
                break;
            }
        }
        Ret::default()
    }

    /// The section test's game thread: enters the section at `p[0]` (`EnterCriticalSection` at `p[1]`), calls the
    /// busy platform function at `p[2]` with it while holding it, and leaves (`LeaveCriticalSection` at `p[3]`);
    /// then (without the lock) it waits for main to have had its turn before it ends: main reads the owner's
    /// processor time after its wait, and an ended thread's clock is gone on Linux (its `/proc` task with it).
    fn holds_a_section_in_the_busy_function(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        let (section, enter, busy, leave) = (
            e.mem.u32(p),
            e.mem.u32(p + 4),
            e.mem.u32(p + 8),
            e.mem.u32(p + 0xc),
        );
        e.call(enter, &args![section]);
        e.call(busy, &args![section]);
        e.call(leave, &args![section]);
        while !MAIN_DONE.load(Ordering::SeqCst) {
            std::thread::yield_now();
        }
        Ret::default()
    }

    /// Main's wait for a game critical section names its owner: the section, the game thread, the platform
    /// function it was in while holding the section, and (where the system tells it) that it was working.
    /// Handshakes, no race against a clock: the owner holds the section until main waits for it, and lives until
    /// main has read its processor time.
    #[test]
    fn main_s_long_wait_for_a_section_names_its_owner() {
        let _one = guard(&HOLDER_TESTS);
        let (mut e, slot) = engine_with_imports();
        let busy = slot("D3DPERF_SetOptions");
        e.register(busy, busy_until_main_waits);
        e.register(0x0040_f100, holds_a_section_in_the_busy_function);
        start(&mut e).expect("real threads on");
        ctx(&e).frame_begins(false);
        let section = e.mem.alloc(0x18);
        e.call(slot("InitializeCriticalSection"), &args![section]);
        let p = e.mem.alloc(0x10);
        for (i, word) in [
            section,
            slot("EnterCriticalSection"),
            busy,
            slot("LeaveCriticalSection"),
        ]
        .into_iter()
        .enumerate()
        {
            e.mem.set_u32(p + 4 * i as u32, word);
        }
        BUSY_STARTED.store(false, Ordering::SeqCst);
        MAIN_DONE.store(false, Ordering::SeqCst);
        let h = e
            .call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0040_f100u32, p, 0u32, 0u32],
            )
            .eax;
        while !BUSY_STARTED.load(Ordering::SeqCst) {
            std::thread::yield_now();
        }
        let _ = crate::hitch::take_section_holder(e.kernel.id());
        e.call(slot("EnterCriticalSection"), &args![section]);
        e.call(slot("LeaveCriticalSection"), &args![section]);
        MAIN_DONE.store(true, Ordering::SeqCst);
        let owned = crate::hitch::take_section_holder(e.kernel.id()).expect("a named owner");
        assert_eq!(owned.section, section);
        assert_eq!(owned.call_name, "D3DPERF_SetOptions");
        assert_eq!(owned.start, 0x0040_f100);
        assert_ne!(owned.thread, 0);
        assert!(owned.wait_ns >= 100_000_000, "{owned:?}");
        if cfg!(any(windows, target_os = "linux")) {
            let cpu = owned.cpu_ns.expect("the owner's processor time");
            assert!(cpu * 2 >= owned.wait_ns, "working: {owned:?}");
        }
        assert_eq!(
            e.call(slot("WaitForSingleObject"), &args![h, STRESS_TIMEOUT_MS])
                .eax,
            0
        );
    }

    /// What [`calls_back_game_code`] saw in its work: 1 the kernel lock still held, 2 given back.
    static HELD_IN_CALLBACK: AtomicU32 = AtomicU32::new(0);
    static OUTER_SLOT: AtomicU32 = AtomicU32::new(0);

    /// A platform function that runs game code of its own through [`without_kernel_lock_mut_if_outermost`] (as
    /// DirectShow's `Render` runs the game's stream reader).
    fn calls_back_game_code(e: &mut Engine, _: &[u32]) -> Ret {
        let w = ctx(e).world;
        let held = without_kernel_lock_mut_if_outermost(e, |_| w.kernel.held_here());
        HELD_IN_CALLBACK.store(if held { 1 } else { 2 }, Ordering::SeqCst);
        assert!(w.kernel.held_here(), "taken back after the work");
        Ret::default()
    }

    /// A platform function that calls the one at `OUTER_SLOT` inside its own hold.
    fn calls_the_callback_nested(e: &mut Engine, _: &[u32]) -> Ret {
        let slot = OUTER_SLOT.load(Ordering::SeqCst);
        e.call(slot, &args![0u32]);
        Ret::default()
    }

    /// The engine-taking form gives the kernel lock back for an outermost call's work and keeps it in a nested one.
    #[test]
    fn game_code_called_back_runs_without_the_kernel_lock_only_when_outermost() {
        let (mut e, slot) = engine_with_imports();
        let outer = slot("D3DPERF_SetOptions");
        let nested = slot("GetDoubleClickTime");
        OUTER_SLOT.store(outer, Ordering::SeqCst);
        e.register(outer, calls_back_game_code);
        e.register(nested, calls_the_callback_nested);
        start(&mut e).expect("real threads on");
        end_start_hold_for_tests(&e);
        e.call(outer, &args![0u32]);
        assert_eq!(
            HELD_IN_CALLBACK.load(Ordering::SeqCst),
            2,
            "given back when outermost"
        );
        e.call(nested, &args![]);
        assert_eq!(
            HELD_IN_CALLBACK.load(Ordering::SeqCst),
            1,
            "kept when nested"
        );
    }

    /// What [`records_the_hold`] saw inside its work: 1 the kernel lock still held, 2 given back.
    static HELD_IN_WORK: AtomicU32 = AtomicU32::new(0);

    /// A platform function whose work runs through [`without_kernel_lock_if_outermost`] (as `ReadFile`'s disk read).
    fn records_the_hold(e: &mut Engine, _: &[u32]) -> Ret {
        let w = ctx(e).world;
        let held = without_kernel_lock_if_outermost(e, || w.kernel.held_here());
        HELD_IN_WORK.store(if held { 1 } else { 2 }, Ordering::SeqCst);
        assert!(w.kernel.held_here(), "taken back after the work");
        Ret::default()
    }

    /// A platform function that calls the one at `RECORDS_SLOT` inside its own hold.
    fn calls_it_nested(e: &mut Engine, _: &[u32]) -> Ret {
        let slot = RECORDS_SLOT.load(Ordering::SeqCst);
        e.call(slot, &args![0u32]);
        Ret::default()
    }

    static RECORDS_SLOT: AtomicU32 = AtomicU32::new(0);

    /// A platform function the game called directly gives the kernel lock back for its work (other threads'
    /// platform calls go on meanwhile) and has it again after; one called inside another platform function's hold
    /// keeps it, since the outer one may be part way through changing platform state.
    #[test]
    fn work_outside_the_kernel_lock_only_in_an_outermost_call() {
        let (mut e, slot) = engine_with_imports();
        let records = slot("D3DPERF_SetOptions");
        let nested = slot("GetDoubleClickTime");
        RECORDS_SLOT.store(records, Ordering::SeqCst);
        e.register(records, records_the_hold);
        e.register(nested, calls_it_nested);
        start(&mut e).expect("real threads on");
        end_start_hold_for_tests(&e);
        e.call(records, &args![0u32]);
        assert_eq!(
            HELD_IN_WORK.load(Ordering::SeqCst),
            2,
            "given back when outermost"
        );
        e.call(nested, &args![]);
        assert_eq!(HELD_IN_WORK.load(Ordering::SeqCst), 1, "kept when nested");
    }

    /// The next test's other thread and platform functions: the slots, and the steps the threads hand over.
    static ERROR_99_SLOT: AtomicU32 = AtomicU32::new(0);
    static GET_ERROR_SLOT: AtomicU32 = AtomicU32::new(0);
    static OTHER_GO: AtomicU32 = AtomicU32::new(0);
    static OTHER_DONE: AtomicU32 = AtomicU32::new(0);
    static SEEN_IN_WINDOW: AtomicU32 = AtomicU32::new(0);

    /// A platform function that leaves the last-error code 99 in the kernel table.
    fn leaves_error_99(e: &mut Engine, _: &[u32]) -> Ret {
        e.kernel.last_error = 99;
        Ret::default()
    }

    /// The other game thread: once told, makes that platform call, then says so.
    fn other_thread_errs(e: &mut Engine, _: &[u32]) -> Ret {
        while OTHER_GO.load(Ordering::SeqCst) == 0 {
            std::thread::yield_now();
        }
        e.call(ERROR_99_SLOT.load(Ordering::SeqCst), &args![]);
        OTHER_DONE.store(1, Ordering::SeqCst);
        Ret::default()
    }

    /// A platform function that sets its own last-error code (7), then runs game code with the kernel lock given
    /// back: that code reads its thread's code (`GetLastError`), and lets the other thread leave 99 in the table.
    fn errs_then_gives_back(e: &mut Engine, _: &[u32]) -> Ret {
        e.kernel.last_error = 7;
        without_kernel_lock_mut_if_outermost(e, |e| {
            let seen = e.call(GET_ERROR_SLOT.load(Ordering::SeqCst), &args![]).eax;
            SEEN_IN_WINDOW.store(seen, Ordering::SeqCst);
            OTHER_GO.store(1, Ordering::SeqCst);
            while OTHER_DONE.load(Ordering::SeqCst) == 0 {
                std::thread::yield_now();
            }
        });
        Ret::default()
    }

    /// While a platform function runs game code with the kernel lock given back, another thread's platform call
    /// leaves its own last-error code in the kernel table; the first thread still reads its own afterwards (and its
    /// game code in the window read it too), as on Windows, where the code is each thread's.
    #[test]
    fn a_thread_keeps_its_last_error_across_the_lock_given_back() {
        let (mut e, slot) = engine_with_imports();
        let outer = slot("D3DPERF_SetOptions");
        ERROR_99_SLOT.store(slot("GetDoubleClickTime"), Ordering::SeqCst);
        GET_ERROR_SLOT.store(slot("GetLastError"), Ordering::SeqCst);
        e.register(outer, errs_then_gives_back);
        e.register(slot("GetDoubleClickTime"), leaves_error_99);
        e.register(0x0040_2000, other_thread_errs);
        start(&mut e).expect("real threads on");
        end_start_hold_for_tests(&e);
        e.call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_2000u32, 0u32, 0u32, 0u32],
        );
        e.call(outer, &args![0u32]);
        assert_eq!(OTHER_DONE.load(Ordering::SeqCst), 1, "the other thread ran");
        assert_eq!(
            SEEN_IN_WINDOW.load(Ordering::SeqCst),
            7,
            "read in the window"
        );
        assert_eq!(
            e.call(slot("GetLastError"), &args![]).eax,
            7,
            "its own code after"
        );
    }

    /// The next test's other thread, its platform call, and the steps the threads hand over.
    static SLEEP_ERROR_SLOT: AtomicU32 = AtomicU32::new(0);
    static SLEEP_GO: AtomicU32 = AtomicU32::new(0);
    static SLEEP_DONE: AtomicU32 = AtomicU32::new(0);

    /// The other game thread of the next test: once told, makes a platform call that leaves 99 in the table.
    fn other_thread_errs_while_slept(e: &mut Engine, _: &[u32]) -> Ret {
        while SLEEP_GO.load(Ordering::SeqCst) == 0 {
            std::thread::yield_now();
        }
        e.call(SLEEP_ERROR_SLOT.load(Ordering::SeqCst), &args![]);
        SLEEP_DONE.store(1, Ordering::SeqCst);
        Ret::default()
    }

    /// A platform function that sets its own last-error code (7), then sleeps through the thread host (which gives
    /// the kernel lock back, as `ov_read`'s game thread does while its decoder works) until the other thread has left
    /// 99 in the table.
    fn errs_then_sleeps(e: &mut Engine, _: &[u32]) -> Ret {
        e.kernel.last_error = 7;
        SLEEP_GO.store(1, Ordering::SeqCst);
        while SLEEP_DONE.load(Ordering::SeqCst) == 0 {
            crate::thread_host::host_for(e).sleep(e, 1, crate::units::platform::signalled);
        }
        Ret::default()
    }

    /// A sleep (and so a wait) inside a platform function gives the kernel lock back; the thread still reads its own
    /// last-error code after it, whatever another thread's platform call left in the table meanwhile.
    #[test]
    fn a_thread_keeps_its_last_error_across_a_sleep_under_the_lock() {
        let (mut e, slot) = engine_with_imports();
        let outer = slot("D3DPERF_SetOptions");
        SLEEP_ERROR_SLOT.store(slot("GetDoubleClickTime"), Ordering::SeqCst);
        e.register(outer, errs_then_sleeps);
        e.register(slot("GetDoubleClickTime"), leaves_error_99);
        e.register(0x0040_2100, other_thread_errs_while_slept);
        start(&mut e).expect("real threads on");
        end_start_hold_for_tests(&e);
        e.call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_2100u32, 0u32, 0u32, 0u32],
        );
        e.call(outer, &args![0u32]);
        assert_eq!(SLEEP_DONE.load(Ordering::SeqCst), 1, "the other thread ran");
        assert_eq!(
            e.call(slot("GetLastError"), &args![]).eax,
            7,
            "its own code after the sleep"
        );
    }

    /// The next test's platform call that leaves 99.
    static OBJECT_ERROR_SLOT: AtomicU32 = AtomicU32::new(0);

    /// The other game thread of the next test: once main is listed as waiting (on this thread's handle), makes a
    /// platform call that leaves 99 in the table, then ends (which wakes main).
    fn other_thread_errs_while_main_waits(e: &mut Engine, _: &[u32]) -> Ret {
        let w = ctx(e).world;
        while w.waiters_n.load(Ordering::SeqCst) == 0 {
            std::thread::yield_now();
        }
        e.call(OBJECT_ERROR_SLOT.load(Ordering::SeqCst), &args![]);
        Ret::default()
    }

    /// `WaitForSingleObject` on a kernel object (a thread's handle) gives the kernel lock back while it waits; the
    /// caller still reads its own last-error code after, whatever another thread's platform call left in the table.
    #[test]
    fn a_thread_keeps_its_last_error_across_a_wait_on_an_object() {
        let (mut e, slot) = engine_with_imports();
        OBJECT_ERROR_SLOT.store(slot("GetDoubleClickTime"), Ordering::SeqCst);
        e.register(slot("GetDoubleClickTime"), leaves_error_99);
        e.register(0x0040_2200, other_thread_errs_while_main_waits);
        start(&mut e).expect("real threads on");
        end_start_hold_for_tests(&e);
        let thread = e
            .call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0040_2200u32, 0u32, 0u32, 0u32],
            )
            .eax;
        e.call(slot("SetLastError"), &args![7u32]);
        let waited = e
            .call(slot("WaitForSingleObject"), &args![thread, 5000u32])
            .eax;
        assert_eq!(waited, 0, "the thread ended");
        assert_eq!(
            e.call(slot("GetLastError"), &args![]).eax,
            7,
            "its own code after the wait"
        );
    }

    /// The next test's slots and the steps the threads hand over.
    static SECTION_ERROR_SLOT: AtomicU32 = AtomicU32::new(0);
    static SECTION_ENTER_SLOT: AtomicU32 = AtomicU32::new(0);
    static SECTION_LEAVE_SLOT: AtomicU32 = AtomicU32::new(0);
    static SECTION_OWNED: AtomicU32 = AtomicU32::new(0);

    /// The other game thread of the next test: takes the section (its address is the parameter), and once main
    /// waits for it makes a platform call that leaves 99 in the table, then leaves the section.
    fn other_thread_holds_the_section(e: &mut Engine, a: &[u32]) -> Ret {
        let section = a[0];
        e.call(SECTION_ENTER_SLOT.load(Ordering::SeqCst), &args![section]);
        SECTION_OWNED.store(1, Ordering::SeqCst);
        while e.mem.u32(section + 4) == 0 {
            std::thread::yield_now();
        }
        e.call(SECTION_ERROR_SLOT.load(Ordering::SeqCst), &args![]);
        e.call(SECTION_LEAVE_SLOT.load(Ordering::SeqCst), &args![section]);
        Ret::default()
    }

    /// A platform function that sets its own last-error code (7), then enters the section (another thread holds it:
    /// the wait gives the kernel lock back) and leaves it.
    fn errs_then_enters(e: &mut Engine, a: &[u32]) -> Ret {
        e.kernel.last_error = 7;
        e.call(SECTION_ENTER_SLOT.load(Ordering::SeqCst), &args![a[0]]);
        e.call(SECTION_LEAVE_SLOT.load(Ordering::SeqCst), &args![a[0]]);
        Ret::default()
    }

    /// `EnterCriticalSection` inside a platform function, on a section another thread holds, waits with the kernel
    /// lock given back; the caller still reads its own last-error code after.
    #[test]
    fn a_thread_keeps_its_last_error_across_a_wait_for_a_section() {
        let (mut e, slot) = engine_with_imports();
        let outer = slot("D3DPERF_SetOptions");
        SECTION_ERROR_SLOT.store(slot("GetDoubleClickTime"), Ordering::SeqCst);
        SECTION_ENTER_SLOT.store(slot("EnterCriticalSection"), Ordering::SeqCst);
        SECTION_LEAVE_SLOT.store(slot("LeaveCriticalSection"), Ordering::SeqCst);
        e.register(outer, errs_then_enters);
        e.register(slot("GetDoubleClickTime"), leaves_error_99);
        e.register(0x0040_2300, other_thread_holds_the_section);
        start(&mut e).expect("real threads on");
        end_start_hold_for_tests(&e);
        let section = e.mem.alloc(0x18);
        e.call(slot("InitializeCriticalSection"), &args![section]);
        e.call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_2300u32, section, 0u32, 0u32],
        );
        while SECTION_OWNED.load(Ordering::SeqCst) == 0 {
            std::thread::yield_now();
        }
        e.call(outer, &args![section]);
        assert_eq!(
            e.call(slot("GetLastError"), &args![]).eax,
            7,
            "its own code after the section wait"
        );
    }

    /// Timed waits racing releases: four game threads retry 1-3 ms waits on one semaphore while
    /// the main thread releases 20,000 units one at a time without waiting. Each unit is taken
    /// once: none lost to a wait timing out as it is released, none taken twice.
    #[test]
    fn timed_waits_racing_releases_take_each_unit_once() {
        const EACH: u32 = 5_000;
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        ctx(&e).frame_begins(false);
        let (sem, count, threads) = semaphore_takers(&mut e, &slot, EACH, [1, 1, 2, 3]);
        let release = slot("ReleaseSemaphore");
        for i in 0..4 * EACH {
            e.call(release, &args![sem, 1u32, 0u32]);
            if i % 64 == 0 {
                std::thread::yield_now();
            }
        }
        let wait = slot("WaitForSingleObject");
        let mut short = 0;
        for (p, h) in threads {
            assert_eq!(
                e.call(wait, &args![h, STRESS_TIMEOUT_MS]).eax,
                0,
                "a thread ended"
            );
            short += e.mem.u32(p + 0x1c);
        }
        assert_eq!(shared_count(&e, count), 4 * EACH);
        assert_eq!(
            e.call(wait, &args![sem, 0u32]).eax,
            0x102,
            "a unit left over"
        );
        eprintln!("timed waits racing releases: {short} short waits timed out");
    }

    /// Takes units of the semaphore at +0 with `WaitForSingleObject(.., 0)` (at +4) until the word
    /// at +0xc is set, counting them at +8 (`InterlockedIncrement` at +0x10).
    fn racing_taker(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        let (sem, wait, increment) = (e.mem.u32(p), e.mem.u32(p + 4), e.mem.u32(p + 0x10));
        while e.mem.u32(p + 0xc) == 0 {
            if e.call(wait, &args![sem, 0u32]).eax == 0 {
                e.call(increment, &args![p + 8]);
            }
        }
        Ret::default()
    }

    /// Waits on the event at +0 for good (a live thread's handle for the tests below).
    fn waits_for_good(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        e.call(e.mem.u32(p + 4), &args![e.mem.u32(p), 0xffff_ffffu32]);
        Ret::default()
    }

    /// A live game thread (waiting on a new event): its handle and the event that ends it.
    fn live_thread(e: &mut Engine, slot: &impl Fn(&str) -> u32) -> (u32, u32) {
        e.register(0x0041_1000, waits_for_good);
        let end = e
            .call(slot("CreateEventA"), &args![0u32, 0u32, 0u32, 0u32])
            .eax;
        let p = e.mem.alloc(8);
        e.mem.set_u32(p, end);
        e.mem.set_u32(p + 4, slot("WaitForSingleObject"));
        let h = e
            .call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0041_1000u32, p, 0u32, 0u32],
            )
            .eax;
        (h, end)
    }

    /// A wait for any of a semaphore and a live thread's handle (the kernel lock's path) against
    /// threads taking the semaphore off the kernel lock: each unit is taken once, by one of them
    /// (a wait that answered for a unit another thread took would count it twice).
    #[test]
    fn a_mixed_wait_for_any_takes_only_units_it_got() {
        const UNITS: u32 = 20_000;
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        ctx(&e).frame_begins(false);
        e.register(0x0041_0000, racing_taker);
        let sem = e
            .call(
                slot("CreateSemaphoreA"),
                &args![0u32, 0u32, 0x7fff_ffffu32, 0u32],
            )
            .eax;
        let p = e.mem.alloc(0x14);
        for (at, word) in [
            (0, sem),
            (4, slot("WaitForSingleObject")),
            (0x10, slot("InterlockedIncrement")),
        ] {
            e.mem.set_u32(p + at, word);
        }
        let takers: Vec<u32> = (0..2)
            .map(|_| {
                e.call(
                    slot("CreateThread"),
                    &args![0u32, 0u32, 0x0041_0000u32, p, 0u32, 0u32],
                )
                .eax
            })
            .collect();
        let (thread, end) = live_thread(&mut e, &slot);
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, sem);
        e.mem.set_u32(list + 4, thread);
        let (release, multiple) = (slot("ReleaseSemaphore"), slot("WaitForMultipleObjects"));
        let mut mine = 0;
        for _ in 0..UNITS {
            e.call(release, &args![sem, 1u32, 0u32]);
            if e.call(multiple, &args![2u32, list, 0u32, 0u32]).eax == 0 {
                mine += 1;
            }
        }
        e.mem.set_u32(p + 0xc, 1);
        let wait = slot("WaitForSingleObject");
        for h in takers {
            assert_eq!(e.call(wait, &args![h, STRESS_TIMEOUT_MS]).eax, 0);
        }
        let mut left = 0;
        while e.call(wait, &args![sem, 0u32]).eax == 0 {
            left += 1;
        }
        let theirs = shared_count(&e, p + 8);
        assert_eq!(
            mine + theirs + left,
            UNITS,
            "mine {mine}, theirs {theirs}, left {left}"
        );
        e.call(slot("SetEvent"), &args![end]);
    }

    /// The passes of blocked waits so far that a wake ended or that did not park at all, and the
    /// passes whose park returned without a wake ([`World::unwoken`]: a timeout, or the system's
    /// early return of a park). Those early returns are not this module's doing: other tests in
    /// this process wake threads on many addresses, and then parks on Windows return early
    /// (hundreds of times a second, 2026-11-11); a wait loop looks once and parks again.
    fn woken_passes(world: &World) -> (u64, u64) {
        // Read first: a pass counts in `wakes` before `unwoken` ([`World::count_pass`]), so a pass
        // between the two loads is at most one too many here (a difference of two readings takes
        // it with `saturating_sub`).
        let unwoken = world.unwoken.load(Ordering::SeqCst);
        let all = world.wakes.load(Ordering::SeqCst);
        (all - unwoken, unwoken)
    }

    /// A wait for all of a semaphore with a unit and a live thread's handle waits (parked) for
    /// its timeout, taking nothing, rather than looking again and again. Counted: the passes a
    /// wake or no park ended ([`woken_passes`]); a spinning wait makes thousands.
    #[test]
    fn a_wait_for_all_with_one_object_free_does_not_spin() {
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        ctx(&e).frame_begins(false);
        let sem = e
            .call(slot("CreateSemaphoreA"), &args![0u32, 1u32, 1u32, 0u32])
            .eax;
        let (thread, end) = live_thread(&mut e, &slot);
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, sem);
        e.mem.set_u32(list + 4, thread);
        let world = ctx(&e).world;
        let (before, unwoken_before) = woken_passes(world);
        let got = e
            .call(
                slot("WaitForMultipleObjects"),
                &args![2u32, list, 1u32, 200u32],
            )
            .eax;
        let (after, unwoken_after) = woken_passes(world);
        let (passes, unwoken) = (after.saturating_sub(before), unwoken_after - unwoken_before);
        eprintln!("a 200 ms wait for all: {passes} passes, {unwoken} parks returned unwoken");
        assert_eq!(got, 0x102);
        assert!(
            passes < 50,
            "{passes} passes in a 200 ms wait (and {unwoken} parks that returned without a wake)"
        );
        assert_eq!(
            e.call(slot("WaitForSingleObject"), &args![sem, 0u32]).eax,
            0,
            "the unit was taken"
        );
        e.call(slot("SetEvent"), &args![end]);
    }

    /// Two game threads waiting for all of a set manual-reset event and a reset auto-reset one
    /// do not wake each other while the second stays reset; each goes on when it is set. Counted
    /// once both wait: the passes a wake or no park ended ([`woken_passes`]); two waits that wake
    /// each other make thousands.
    #[test]
    fn two_waits_for_all_do_not_wake_each_other() {
        /// `WaitForMultipleObjects(2, +0, all, INFINITE)` (at +8), then stores 1 at +0xc.
        fn waits_for_both(e: &mut Engine, a: &[u32]) -> Ret {
            let p = a[0];
            let multiple = e.mem.u32(p + 8);
            e.call(multiple, &args![2u32, p, 1u32, STRESS_TIMEOUT_MS]);
            e.mem.set_u32(p + 0xc, 1);
            Ret::default()
        }
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        ctx(&e).frame_begins(false);
        e.register(0x0041_2000, waits_for_both);
        let create = slot("CreateEventA");
        let manual = e.call(create, &args![0u32, 1u32, 1u32, 0u32]).eax;
        let auto = e.call(create, &args![0u32, 0u32, 0u32, 0u32]).eax;
        let blocks: Vec<u32> = (0..2)
            .map(|_| {
                let p = e.mem.alloc(0x10);
                e.mem.set_u32(p, manual);
                e.mem.set_u32(p + 4, auto);
                e.mem.set_u32(p + 8, slot("WaitForMultipleObjects"));
                e.call(
                    slot("CreateThread"),
                    &args![0u32, 0u32, 0x0041_2000u32, p, 0u32, 0u32],
                );
                p
            })
            .collect();
        let world = ctx(&e).world;
        // Both queued on both events before the count starts (a busy machine may start them late).
        let queued = |h: u32| world.sync_object(h).map_or(0, |o| o.queued());
        let since = std::time::Instant::now();
        while queued(manual) < 2 || queued(auto) < 2 {
            assert!(
                since.elapsed() < Duration::from_secs(10),
                "the waiters never waited"
            );
            std::thread::yield_now();
        }
        let (before, unwoken_before) = woken_passes(world);
        std::thread::sleep(Duration::from_millis(100));
        let (after, unwoken_after) = woken_passes(world);
        let (passes, unwoken) = (after.saturating_sub(before), unwoken_after - unwoken_before);
        eprintln!("two waits for all, 100 ms: {passes} passes, {unwoken} parks returned unwoken");
        assert!(
            passes < 20,
            "{passes} passes in 100 ms with nothing set (and {unwoken} parks that returned without a wake)"
        );
        let set = slot("SetEvent");
        for _ in 0..2 {
            e.call(set, &args![auto]);
            let since = std::time::Instant::now();
            while blocks.iter().filter(|&&p| e.mem.u32(p + 0xc) == 1).count() < 1 {
                assert!(since.elapsed() < Duration::from_secs(10), "nobody went on");
                std::thread::yield_now();
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let since = std::time::Instant::now();
        while blocks.iter().any(|&p| e.mem.u32(p + 0xc) == 0) {
            assert!(
                since.elapsed() < Duration::from_secs(10),
                "a waiter never went on"
            );
            std::thread::yield_now();
        }
    }

    /// A wait made while the kernel lock is held (inside a kernel-locked platform call, as a window
    /// procedure the game runs from `DispatchMessageA`) gives the lock back while it waits: the
    /// game thread that sets the event takes the kernel lock first (`CreateEventA`).
    #[test]
    fn a_wait_under_the_kernel_lock_gives_it_back() {
        /// Makes an event (the kernel lock), then sets the event at +0 (`SetEvent` at +8,
        /// `CreateEventA` at +4).
        fn setter(e: &mut Engine, a: &[u32]) -> Ret {
            let p = a[0];
            let (event, create, set) = (e.mem.u32(p), e.mem.u32(p + 4), e.mem.u32(p + 8));
            e.call(create, &args![0u32, 0u32, 0u32, 0u32]);
            e.call(set, &args![event]);
            Ret::default()
        }
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        ctx(&e).frame_begins(false);
        e.register(0x0040_f000, setter);
        let event = e
            .call(slot("CreateEventA"), &args![0u32, 0u32, 0u32, 0u32])
            .eax;
        let p = e.mem.alloc(0x10);
        for (at, word) in [(0, event), (4, slot("CreateEventA")), (8, slot("SetEvent"))] {
            e.mem.set_u32(p + at, word);
        }
        let world = ctx(&e).world;
        world.kernel.lock(world);
        e.call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_f000u32, p, 0u32, 0u32],
        );
        let got = e
            .call(
                slot("WaitForSingleObject"),
                &args![event, STRESS_TIMEOUT_MS],
            )
            .eax;
        world.kernel.unlock();
        assert_eq!(got, 0, "the wait held the kernel lock the setter needed");
    }

    /// A tasklet pool as the exe's (`00b023f0`: workers waiting on one semaphore, a release of one
    /// unit a job): four game threads with long waits take 50,000 single releases the main thread
    /// makes without waiting. Every unit is taken once, none lost to a missed wake (a long wait
    /// would time out) and none left over; the time it took is printed, a measure of the waits'
    /// and releases' cost across threads.
    #[test]
    fn a_pool_of_workers_takes_every_single_release() {
        const EACH: u32 = 12_500;
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        ctx(&e).frame_begins(false);
        let (sem, count, threads) = semaphore_takers(&mut e, &slot, EACH, [STRESS_TIMEOUT_MS; 4]);
        let release = slot("ReleaseSemaphore");
        let started = std::time::Instant::now();
        for _ in 0..4 * EACH {
            assert_eq!(e.call(release, &args![sem, 1u32, 0u32]).eax, 1);
        }
        let wait = slot("WaitForSingleObject");
        for (p, h) in threads {
            assert_eq!(e.call(wait, &args![h, STRESS_TIMEOUT_MS]).eax, 0);
            assert_eq!(e.mem.u32(p + 0x18), 0, "a long wait timed out");
        }
        let took = started.elapsed();
        assert_eq!(shared_count(&e, count), 4 * EACH);
        assert_eq!(
            e.call(wait, &args![sem, 0u32]).eax,
            0x102,
            "a unit left over"
        );
        eprintln!(
            "a pool of four workers took {} single releases in {:.1} ms",
            4 * EACH,
            took.as_secs_f64() * 1000.0
        );
    }

    /// Turns a hang of the main thread into a failure: after `secs`, unless the answered flag is
    /// set, the world is stopped as a game thread's stop stops it, which ends the main thread's
    /// waits for a section or an object with that stop (a panic in the test).
    fn watchdog(world: &'static World, secs: u64) -> std::sync::Arc<AtomicBool> {
        let done = std::sync::Arc::new(AtomicBool::new(false));
        let flag = std::sync::Arc::clone(&done);
        std::thread::spawn(move || {
            let until = std::time::Instant::now() + Duration::from_secs(secs);
            while std::time::Instant::now() < until {
                if flag.load(Ordering::SeqCst) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            guard(&world.stopped)
                .get_or_insert_with(|| "watchdog: a wait that never ended (a lost wake)".into());
            world.any_stop.store(true, Ordering::SeqCst);
            world.wake_all_waiters();
        });
        done
    }

    /// Four game threads and the main thread enter and leave one section 20,000 times each,
    /// adding 1 to a plain word inside it, the section made with `spin` (`None`: plain
    /// `InitializeCriticalSection`, Windows' 2000): the sum is exact (one holder at a time), and
    /// every thread gets through (a leave wakes one waiter, and none is left parked while the
    /// section is free). The main thread left asleep fails the test through [`watchdog`].
    fn contended_section(spin: Option<u32>) {
        const EACH: u32 = 20_000;
        /// The block at `a[0]`: +0 the section, +4 `EnterCriticalSection`, +8
        /// `LeaveCriticalSection`, +0xc the word it adds to.
        fn adder(e: &mut Engine, a: &[u32]) -> Ret {
            let p = a[0];
            let (section, enter) = (e.mem.u32(p), e.mem.u32(p + 4));
            let (leave, word) = (e.mem.u32(p + 8), e.mem.u32(p + 0xc));
            for _ in 0..EACH {
                e.call(enter, &args![section]);
                let v = e.mem.u32(word);
                std::hint::spin_loop();
                e.mem.set_u32(word, v + 1);
                e.call(leave, &args![section]);
            }
            Ret::default()
        }
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        ctx(&e).frame_begins(false);
        e.register(0x0040_f000, adder);
        let section = e.mem.alloc(0x20);
        match spin {
            Some(spin) => {
                let init = slot("InitializeCriticalSectionAndSpinCount");
                e.call(init, &args![section, spin]);
            }
            None => {
                e.call(slot("InitializeCriticalSection"), &args![section]);
            }
        }
        let word = e.mem.alloc(4);
        let p = e.mem.alloc(0x10);
        let words = [
            section,
            slot("EnterCriticalSection"),
            slot("LeaveCriticalSection"),
            word,
        ];
        for (i, w) in words.into_iter().enumerate() {
            e.mem.set_u32(p + 4 * i as u32, w);
        }
        let handles: Vec<u32> = (0..4)
            .map(|_| {
                e.call(
                    slot("CreateThread"),
                    &args![0u32, 0u32, 0x0040_f000u32, p, 0u32, 0u32],
                )
                .eax
            })
            .collect();
        let done = watchdog(ctx(&e).world, 30);
        adder(&mut e, &[p]);
        let wait = slot("WaitForSingleObject");
        for h in handles {
            assert_eq!(
                e.call(wait, &args![h, STRESS_TIMEOUT_MS]).eax,
                0,
                "a thread got stuck"
            );
        }
        done.store(true, Ordering::SeqCst);
        assert_eq!(e.mem.u32(word), 5 * EACH);
        assert_eq!(e.mem.u32(section + 0xc), 0, "the section is free");
    }

    /// [`contended_section`] with a spin count of 1: most waits park.
    #[test]
    fn a_contended_section_lets_one_in_at_a_time_and_loses_no_waiter() {
        contended_section(Some(1));
    }

    /// [`contended_section`] with Windows' default spin (2000 tries before parking).
    #[test]
    fn a_contended_section_with_the_default_spin_loses_no_waiter() {
        contended_section(None);
    }

    /// Rounds of the `WaitForMultipleObjects` stress tests. Their block: +0 and +4 two
    /// auto-reset events (the handle array), +8 the acknowledgement event, +0xc
    /// `WaitForMultipleObjects`, +0x10 `SetEvent`, +0x14 `WaitForSingleObject`, +0x18 wait-all
    /// (1) or wait-any (0); the game thread writes +0x1c rounds done, +0x20 wrong answers, +0x24
    /// 1 when a wait timed out.
    const MULTI_ROUNDS: u32 = 20_000;

    /// The game thread of the `WaitForMultipleObjects` stress tests ([`MULTI_ROUNDS`] waits): a
    /// wait-any must answer the event the main thread set this round (alternately the first and
    /// the second); a wait-all must have taken both (neither still set after it).
    fn multi_waiter(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        let (first, second, ack) = (e.mem.u32(p), e.mem.u32(p + 4), e.mem.u32(p + 8));
        let (wait_many, set) = (e.mem.u32(p + 0xc), e.mem.u32(p + 0x10));
        let (wait, all) = (e.mem.u32(p + 0x14), e.mem.u32(p + 0x18));
        let (mut done, mut wrong) = (0, 0);
        for round in 0..MULTI_ROUNDS {
            let got = e
                .call(wait_many, &args![2u32, p, all, STRESS_TIMEOUT_MS])
                .eax;
            if got == 0x102 {
                e.mem.set_u32(p + 0x24, 1);
                break;
            }
            let right = if all != 0 {
                got == 0
                    && e.call(wait, &args![first, 0u32]).eax == 0x102
                    && e.call(wait, &args![second, 0u32]).eax == 0x102
            } else {
                got == round % 2
            };
            if !right {
                wrong += 1;
            }
            done += 1;
            e.call(set, &args![ack]);
        }
        e.mem.set_u32(p + 0x1c, done);
        e.mem.set_u32(p + 0x20, wrong);
        Ret::default()
    }

    /// Runs [`multi_waiter`] (`all`: wait-all) against the main thread's rounds: wait-any, one
    /// event set a round; wait-all, the first set, then (the waiter must not have answered yet)
    /// the second. Every main-thread wait has a timeout, so a lost wake fails.
    fn wait_for_multiple(all: bool) {
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        ctx(&e).frame_begins(false);
        e.register(0x0040_a800, multi_waiter);
        let create = slot("CreateEventA");
        let p = e.mem.alloc(0x40);
        for at in [0, 4, 8] {
            let event = e.call(create, &args![0u32, 0u32, 0u32, 0u32]).eax;
            e.mem.set_u32(p + at, event);
        }
        let (set, wait) = (slot("SetEvent"), slot("WaitForSingleObject"));
        e.mem.set_u32(p + 0xc, slot("WaitForMultipleObjects"));
        e.mem.set_u32(p + 0x10, set);
        e.mem.set_u32(p + 0x14, wait);
        e.mem.set_u32(p + 0x18, u32::from(all));
        let h = e
            .call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0040_a800u32, p, 0u32, 0u32],
            )
            .eax;
        let (first, second, ack) = (e.mem.u32(p), e.mem.u32(p + 4), e.mem.u32(p + 8));
        let mut early = 0;
        for round in 0..MULTI_ROUNDS {
            if all {
                e.call(set, &args![first]);
                std::thread::yield_now();
                if e.call(wait, &args![ack, 0u32]).eax == 0 {
                    early += 1;
                }
                e.call(set, &args![second]);
            } else {
                let event = if round % 2 == 0 { first } else { second };
                e.call(set, &args![event]);
            }
            let got = e.call(wait, &args![ack, STRESS_TIMEOUT_MS]).eax;
            assert_eq!(got, 0, "round {round}: no answer (a lost wake)");
        }
        assert_eq!(e.call(wait, &args![h, STRESS_TIMEOUT_MS]).eax, 0);
        assert_eq!(e.mem.u32(p + 0x24), 0, "the game thread's wait timed out");
        assert_eq!(e.mem.u32(p + 0x1c), MULTI_ROUNDS);
        assert_eq!(e.mem.u32(p + 0x20), 0, "wrong answers");
        assert_eq!(early, 0, "a wait-all ended with one event set");
    }

    /// `WaitForMultipleObjects` for any of two events, 20,000 rounds: each wakes for the event
    /// set and names it.
    #[test]
    fn waiting_for_any_of_two_events_wakes_for_each_and_names_it() {
        wait_for_multiple(false);
    }

    /// `WaitForMultipleObjects` for all of two events, 20,000 rounds: it ends only when both are
    /// set, and takes both.
    #[test]
    fn waiting_for_all_of_two_events_takes_both_at_once() {
        wait_for_multiple(true);
    }

    /// Every game thread's engine context has the run's one kernel table (`KernelRef::id`), while
    /// its engine and its memory view are its own: the key the host's fixes keep run-wide state by
    /// (keyed by the memory view's address, the dialogue topic index answered 0 on other threads).
    #[test]
    fn every_thread_has_the_runs_kernel_table_and_a_memory_view_of_its_own() {
        /// Writes its kernel table's id and its memory view's address at `a[0]`.
        fn ids(e: &mut Engine, a: &[u32]) -> Ret {
            let kernel = e.kernel.id() as u64;
            let view = std::ptr::from_ref(&e.mem) as usize as u64;
            for (i, word) in [kernel, kernel >> 32, view, view >> 32]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(a[0] + 4 * i as u32, word as u32);
            }
            Ret::default()
        }
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        ctx(&e).frame_begins(false);
        e.register(0x0040_a000, ids);
        let p = e.mem.alloc(0x10);
        let h = e
            .call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0040_a000u32, p, 0u32, 0u32],
            )
            .eax;
        let wait = slot("WaitForSingleObject");
        assert_eq!(e.call(wait, &args![h, STRESS_TIMEOUT_MS]).eax, 0);
        let word = |e: &Engine, at: u32| {
            u64::from(e.mem.u32(p + at)) | (u64::from(e.mem.u32(p + at + 4)) << 32)
        };
        assert_eq!(word(&e, 0), e.kernel.id() as u64, "the run's kernel table");
        assert_ne!(
            word(&e, 8),
            std::ptr::from_ref(&e.mem) as usize as u64,
            "a memory view of its own"
        );
    }

    /// A section given no spin count of its own gets the one Windows writes: 2000 tries, with the
    /// dynamic-spin flag (measured, `DEFAULT_SECTION_SPIN`); a spin count given is kept.
    #[test]
    fn a_section_without_a_spin_count_gets_the_windows_default() {
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        ctx(&e).frame_begins(false);
        let section = e.mem.alloc(0x20);
        e.call(slot("InitializeCriticalSection"), &args![section]);
        assert_eq!(e.mem.u32(section + 0x14), 0x0200_07d0);
        let and_spin = slot("InitializeCriticalSectionAndSpinCount");
        e.call(and_spin, &args![section, 0u32]);
        assert_eq!(e.mem.u32(section + 0x14), 0x0200_07d0);
        e.call(and_spin, &args![section, 4000u32]);
        assert_eq!(e.mem.u32(section + 0x14), 4000);
    }

    /// A thread the game made before real threads started, not run yet, starts real with them.

    #[test]
    fn a_thread_made_before_the_start_runs_real() {
        fn mark(e: &mut Engine, a: &[u32]) -> Ret {
            e.mem.set_u32(a[0], 0x5a5a);
            Ret {
                eax: 9,
                ..Ret::default()
            }
        }
        let (mut e, slot) = engine_with_imports();
        e.register(0x0040_4000, mark);
        let p = e.mem.alloc(4);
        let h = e
            .call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0040_4000u32, p, 0u32, 0u32],
            )
            .eax;
        assert_ne!(h, 0);
        start(&mut e).expect("real threads on");
        let waited = e
            .call(slot("WaitForSingleObject"), &args![h, 0xffff_ffffu32])
            .eax;
        assert_eq!(waited, 0, "the thread ended");
        assert_eq!(e.mem.u32(p), 0x5a5a);
    }

    /// A diagnostic keeps real threads off.
    #[test]
    fn a_diagnostic_keeps_threads_stepped() {
        let (mut e, _) = engine_with_imports();
        e.call_log = Some(Vec::new());
        assert!(start(&mut e).is_err());
        assert!(e.real.is_none());
    }

    /// The barrier runs while no game thread runs game code: a thread spinning on interlocked
    /// operations stops at one, and goes on after.
    #[test]
    fn the_barrier_stops_spinning_threads_at_a_safe_point() {
        fn spin(e: &mut Engine, a: &[u32]) -> Ret {
            let p = a[0];
            let inc = e.mem.u32(p);
            while e.mem.u32(p + 8) == 0 {
                e.call(inc, &args![p + 4]);
            }
            Ret::default()
        }
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        e.register(0x0040_3000, spin);
        let p = e.mem.alloc(0x10);
        e.mem.set_u32(p, slot("InterlockedIncrement"));
        let h = e
            .call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0040_3000u32, p, 0u32, 0u32],
            )
            .eax;
        while e.mem.u32(p + 4) < 1000 {
            std::thread::yield_now();
        }
        let world = ctx(&e).world;
        let (before, after) = world.barrier(|| {
            let before = e.mem.u32(p + 4);
            std::thread::sleep(Duration::from_millis(20));
            (before, e.mem.u32(p + 4))
        });
        assert_eq!(before, after, "nothing ran during the barrier");
        e.mem.set_u32(p + 8, 1);
        let wait = slot("WaitForSingleObject");
        assert_eq!(e.call(wait, &args![h, 0xffff_ffffu32]).eax, 0);
    }

    /// The render helpers (`fork_join`, one pool per process, so one test makes it): each job runs
    /// once on every helper and the caller; a helper's panic reaches the caller and the pool goes
    /// on; no helpers is refused; and a barrier asked for from another thread while main forks over
    /// and over never deadlocks (main is counted as running game code, as in a frame).
    #[test]
    fn fork_join_runs_helpers_and_survives_barriers() {
        let (mut e, _slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        let world = ctx(&e).world;
        world.enter_guest();
        assert!(!fork_join(&mut e, 0, &|_: &mut Engine, _: usize| {}));
        // Making the helpers and forking takes nothing from the heap: what it can still hand out
        // and the highest address it has reached stay as they were, and each helper's stack for
        // locals and TLS block lie in the helpers' own area. (Main's TLS block first: the game's
        // main thread has had one since its start, and a fork reads main's x87 word there.)
        let _ = crate::units::crt::x87_control_word(&mut e);
        let heap = (e.mem.heap_available(), e.mem.heap_top());
        let ran = AtomicUsize::new(0);
        let outside = AtomicUsize::new(0);
        assert!(fork_join(&mut e, 2, &|w: &mut Engine, n: usize| {
            ran.fetch_add(1, Ordering::SeqCst);
            if n != 0 {
                let local = w.with_stack(16, |_, local| local.addr());
                let stack = w.guest_stack_region().expect("a helper's stack");
                let area = crate::mem::HELPER_AREA;
                let inside = area.contains(&w.tls())
                    && area.contains(&stack.0)
                    && stack.1 <= area.end
                    && (stack.0..stack.1).contains(&local);
                if !inside {
                    outside.fetch_add(1, Ordering::SeqCst);
                }
            }
        }));
        assert_eq!(ran.load(Ordering::SeqCst), 3);
        assert_eq!(outside.load(Ordering::SeqCst), 0);
        assert_eq!((e.mem.heap_available(), e.mem.heap_top()), heap);
        // Each helper runs with the caller's x87 control word, the engine's copy too: the CRT's
        // `fabs` saves and restores it through `_ctrlfp` (00ec6cde), so the culling walkers keep
        // main's precision (single, 24 bits) past their first `fabs`.
        let main_word = crate::units::crt::x87_control_word(&mut e);
        crate::units::crt::set_x87_control_word(&mut e, 0x007f);
        let wrong = AtomicUsize::new(0);
        assert!(fork_join(&mut e, 2, &|w: &mut Engine, n: usize| {
            if n != 0 {
                let fstcw = crate::units::crt::x87_control_word(w);
                let old = crate::units::crt::ctrlfp(w, 0x133f, 0xffff);
                crate::units::crt::ctrlfp(w, old as u32, 0xffff);
                if fstcw != 0x007f || crate::x87::control_word() != 0x007f {
                    wrong.fetch_add(1, Ordering::SeqCst);
                }
            }
        }));
        crate::units::crt::set_x87_control_word(&mut e, main_word);
        assert_eq!(
            wrong.load(Ordering::SeqCst),
            0,
            "a helper without main's word"
        );
        // While a per-call diagnostic is on, the caller does the work alone.
        e.call_log = Some(Vec::new());
        assert!(!fork_join(&mut e, 2, &|_: &mut Engine, _: usize| {}));
        e.call_log = None;
        assert!(!fork_join(
            &mut e,
            MOST_HELPERS + 1,
            &|_: &mut Engine, _: usize| {}
        ));
        // A job for fewer helpers than the pool has runs on those alone (the other is not counted).
        let numbers = Mutex::new(Vec::new());
        assert!(fork_join(&mut e, 1, &|_: &mut Engine, n: usize| {
            numbers.lock().unwrap().push(n);
        }));
        let mut numbers = numbers.into_inner().unwrap();
        numbers.sort_unstable();
        assert_eq!(numbers, vec![0, 1]);
        assert!(!fork_join(&mut e, 3, &|_: &mut Engine, _: usize| {}));
        // `fork_join_first`: the caller does not wait for a helper that has not started, and no
        // helper is in the job once it returns (the job borrows the caller's locals). With the
        // caller's part waiting for a helper, that helper is waited for.
        let inside = AtomicUsize::new(0);
        for _ in 0..2000 {
            let runs = AtomicUsize::new(0);
            assert!(fork_join_first(&mut e, 2, &|_: &mut Engine, _: usize| {
                inside.fetch_add(1, Ordering::SeqCst);
                runs.fetch_add(1, Ordering::SeqCst);
                inside.fetch_sub(1, Ordering::SeqCst);
            }));
            assert_eq!(
                inside.load(Ordering::SeqCst),
                0,
                "a helper is still in the job"
            );
            let runs = runs.load(Ordering::SeqCst);
            assert!((1..=3).contains(&runs), "the job ran {runs} times");
        }
        let helped = AtomicBool::new(false);
        assert!(fork_join_first(&mut e, 2, &|_: &mut Engine, n: usize| {
            if n == 0 {
                while !helped.load(Ordering::SeqCst) {
                    std::thread::yield_now();
                }
            } else {
                helped.store(true, Ordering::SeqCst);
            }
        }));
        assert!(helped.load(Ordering::SeqCst));
        // And the pool takes whole jobs again after jobs that were withdrawn.
        let ran = AtomicUsize::new(0);
        assert!(fork_join(&mut e, 2, &|_: &mut Engine, _: usize| {
            ran.fetch_add(1, Ordering::SeqCst);
        }));
        assert_eq!(ran.load(Ordering::SeqCst), 3);
        // A second call while one runs stops (here from inside the caller's own part of the job),
        // and the pool goes on after.
        let nested = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            fork_join(&mut e, 2, &|w: &mut Engine, n: usize| {
                if n == 0 {
                    fork_join(w, 1, &|_: &mut Engine, _: usize| {});
                }
            })
        }));
        assert!(nested.is_err(), "a call inside a running fork_join stops");
        assert!(fork_join(&mut e, 2, &|_: &mut Engine, _: usize| {}));
        // Another run's engine may not use the pool: its helpers view this run's memory.
        let (mut other, _) = engine_with_imports();
        let foreign = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            fork_join(&mut other, 1, &|_: &mut Engine, _: usize| {})
        }));
        assert!(foreign.is_err(), "another run's fork stops");
        assert!(!other.mem.is_shared(), "and changes nothing first");
        // The same check runs again once the pool is in hand (two runs that both found no pool:
        // the one that didn't make it stops there). It takes this run and refuses any other.
        let pool = *POOL.get().expect("the pool");
        pool.assert_same_run(e.kernel.id(), Some(world as *const World as usize));
        for (kernel, world_id) in [
            (other.kernel.id(), Some(world as *const World as usize)),
            (e.kernel.id(), None),
        ] {
            let late = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                pool.assert_same_run(kernel, world_id);
            }));
            assert!(late.is_err(), "another kernel or world is another run");
        }
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            fork_join(&mut e, 2, &|_: &mut Engine, n: usize| {
                assert!(n != 1, "helper 1 stops");
            })
        }));
        assert!(caught.is_err(), "a helper's panic reaches the caller");
        // 300 barriers a few hundred microseconds apart (the host asks for one between frames; back to
        // back with no gap, a thread in `enter_guest` can be starved by the next one) while main forks.
        let done = std::sync::Arc::new(AtomicBool::new(false));
        let barriers = {
            let done = std::sync::Arc::clone(&done);
            std::thread::spawn(move || {
                for _ in 0..300 {
                    world.barrier(|| ());
                    std::thread::sleep(Duration::from_micros(300));
                }
                done.store(true, Ordering::SeqCst);
            })
        };
        let mut forks = 0u32;
        while !done.load(Ordering::SeqCst) {
            forks += 1;
            let count = AtomicUsize::new(0);
            assert!(fork_join(&mut e, 2, &|w: &mut Engine, _: usize| {
                w.with_stack(16, |_, _| ());
                count.fetch_add(1, Ordering::SeqCst);
            }));
            assert_eq!(count.load(Ordering::SeqCst), 3);
        }
        barriers.join().expect("the barrier thread");
        assert!(forks > 0);
        world.leave_guest();
    }

    /// A pool fits the helper area beside the drawing helper's slot: one helper at least, and no
    /// more than the slots before the last.
    #[test]
    fn a_pool_fits_beside_the_drawing_helper() {
        assert!(pool_fits(1) && pool_fits(MOST_HELPERS));
        assert!(!pool_fits(0) && !pool_fits(MOST_HELPERS + 1));
        let draw =
            (crate::mem::HELPER_AREA.end - crate::mem::HELPER_SLOT)..crate::mem::HELPER_AREA.end;
        assert!(
            crate::mem::HELPER_AREA.start + MOST_HELPERS as u32 * crate::mem::HELPER_SLOT
                <= draw.start,
            "the pool's highest slot ends below the drawing helper's"
        );
    }

    /// The drawing helper (one per process, so one test makes it), with real threads: a posted job
    /// runs beside its poster (it waits for a signal the poster gives after `post_draw` returns),
    /// on the helper's own engine with the poster's x87 control word (the engine's copy too, so the
    /// CRT's save and restore through `_ctrlfp` keeps it), its TLS block and stack in the helper
    /// area's last slot, taking nothing from the heap, and TLS values of its own; one job at a
    /// time; a post is refused while a per-call diagnostic is on; `wait_draw` waits without joining
    /// and gives the poster's kernel and device locks to the job meanwhile; a job's stop holding a
    /// critical section stops the poster waiting for it with the job's message, comes back at the
    /// join, and the next job starts at the same stack top; a post from inside the job is refused.
    #[test]
    fn the_drawing_helper_runs_beside_its_poster_and_joins() {
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        let world = ctx(&e).world;
        world.enter_guest();
        assert!(!wait_draw(&e) && !join_draw(&e), "nothing posted");
        // Main's TLS block first (the game's main thread has had one since its start).
        let main_word = crate::units::crt::x87_control_word(&mut e);
        let heap = (e.mem.heap_available(), e.mem.heap_top());
        // Single precision, rounding to nearest: not the helper thread's own default.
        crate::units::crt::set_x87_control_word(&mut e, 0x007f);
        // A TLS value of main's: the job's thread has values of its own.
        let index = e.call(slot("TlsAlloc"), &[]).eax;
        e.call(slot("TlsSetValue"), &args![index, 0x1234u32]);
        let tls_get = slot("TlsGetValue");
        let go = std::sync::Arc::new(AtomicBool::new(false));
        type Seen = (bool, [u16; 3], u32, (u32, u32), u32, u32);
        let seen: std::sync::Arc<Mutex<Option<Seen>>> = std::sync::Arc::default();
        let (job_go, job_seen) = (go.clone(), seen.clone());
        assert!(post_draw(
            &mut e,
            Box::new(move |w: &mut Engine| {
                while !job_go.load(Ordering::SeqCst) {
                    std::thread::yield_now();
                }
                let local = w.with_stack(16, |_, local| local.addr());
                let stack = w.guest_stack_region().expect("the helper's stack");
                let tls = w.tls();
                // `fabs`'s save and restore of the control word (00ec6cde through `_ctrlfp`).
                let fstcw = crate::units::crt::x87_control_word(w);
                let old = crate::units::crt::ctrlfp(w, 0x133f, 0xffff);
                crate::units::crt::ctrlfp(w, old as u32, 0xffff);
                let words = [
                    crate::x87::control_word(),
                    fstcw,
                    crate::x87::control_word(),
                ];
                let value = w.call(tls_get, &args![index]).eax;
                *job_seen.lock().unwrap() =
                    Some((on_draw_helper(), words, tls, stack, local, value));
            })
        ));
        crate::units::crt::set_x87_control_word(&mut e, main_word);
        assert!(draw_posted());
        assert!(!post_draw(&mut e, Box::new(|_| {})), "one job at a time");
        assert!(!on_draw_helper());
        // The job can only finish after this: it runs beside main.
        go.store(true, Ordering::SeqCst);
        assert!(join_draw(&e));
        assert!(!draw_posted());
        let (helper, words, tls, stack, local, value) =
            seen.lock().unwrap().take().expect("the job ran");
        assert!(helper, "on_draw_helper on the helper");
        assert_eq!(
            words, [0x007f; 3],
            "the poster's control word: the register, FSTCW, and the register after fabs's ctrlfp"
        );
        assert_eq!(value, 0, "TLS values of its own");
        let own =
            (crate::mem::HELPER_AREA.end - crate::mem::HELPER_SLOT)..crate::mem::HELPER_AREA.end;
        assert!(
            own.contains(&tls)
                && own.contains(&stack.0)
                && stack.1 <= own.end
                && (stack.0..stack.1).contains(&local),
            "TLS {tls:08x}, stack {:08x}..{:08x}, local {local:08x}: not in {:08x}..{:08x}",
            stack.0,
            stack.1,
            own.start,
            own.end
        );
        assert_eq!((e.mem.heap_available(), e.mem.heap_top()), heap);
        // While a per-call diagnostic is on, the poster draws itself.
        e.call_log = Some(Vec::new());
        assert!(!post_draw(&mut e, Box::new(|_| {})), "a call log is on");
        e.call_log = None;
        // `wait_draw` gives the poster's kernel and device locks to the job while it waits.
        world.device.lock(world);
        world.kernel.lock(world);
        assert!(post_draw(
            &mut e,
            Box::new(|w: &mut Engine| {
                let world = ctx(w).world;
                world.device.lock(world);
                world.kernel.lock(world);
                world.kernel.unlock();
                world.device.unlock();
            })
        ));
        assert!(wait_draw(&e));
        assert!(draw_posted(), "waited for, not joined");
        assert!(wait_draw(&e), "a second wait answers at once");
        assert!(
            world.kernel.held_here() && world.device.held_here(),
            "taken again"
        );
        world.kernel.unlock();
        world.device.unlock();
        assert!(join_draw(&e));
        // From inside the drawing job, a post is refused.
        let inner = std::sync::Arc::new(AtomicBool::new(true));
        let job_inner = inner.clone();
        assert!(post_draw(
            &mut e,
            Box::new(move |w: &mut Engine| {
                job_inner.store(post_draw(w, Box::new(|_| {})), Ordering::SeqCst);
            })
        ));
        assert!(join_draw(&e));
        assert!(!inner.load(Ordering::SeqCst));
        // A job that stops while it holds a critical section main waits for: main stops with the
        // job's message instead of waiting for ever; the payload comes back at the join.
        let section = e.mem.alloc(0x18);
        let enter = slot("EnterCriticalSection");
        let holds = std::sync::Arc::new(AtomicBool::new(false));
        let job_holds = holds.clone();
        assert!(post_draw(
            &mut e,
            Box::new(move |w: &mut Engine| {
                w.call(enter, &args![section]);
                job_holds.store(true, Ordering::SeqCst);
                std::thread::sleep(Duration::from_millis(50));
                w.with_stack(16, |_, _| panic!("the job's stop"));
            })
        ));
        while !holds.load(Ordering::SeqCst) {
            std::thread::yield_now();
        }
        let waited = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            e.call(enter, &args![section]);
        }));
        let payload = waited.expect_err("main stops");
        let why = payload
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default();
        assert!(
            why.contains("the job's stop") && why.contains("nv-draw"),
            "main's stop: {why}"
        );
        let joined = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| join_draw(&e)));
        assert!(joined.is_err(), "the job's panic is resumed at the join");
        assert!(!draw_posted());
        // The helper takes jobs after it, at the stack top it had.
        let next = std::sync::Arc::new(AtomicU32::new(0));
        let job_next = next.clone();
        assert!(post_draw(
            &mut e,
            Box::new(move |w: &mut Engine| {
                job_next.store(w.with_stack(16, |_, l| l.addr()), Ordering::SeqCst);
            })
        ));
        assert!(join_draw(&e));
        assert_eq!(next.load(Ordering::SeqCst), local, "the same first local");
        world.leave_guest();
    }
}

// ---------------------------------------------------------------------------------------------
// The world draw's device calls made directly (`NV_DRAW_DIRECT`, step 2 of the native draw path).
//
// The typed draw code calls the Direct3D 9 device about 16,500 times a frame in a crowded street. Each
// call went by address (`Engine::vcall`: the vtable read, the call cache, the call stack, the time
// slice), then through [`device_call`] (a park check, the late-registration check, the device lock
// taken and given back). While the world draw's two halves run with the switch on ([`direct_begin`]),
// [`device_vcall`] reads the vtable slot and calls the device function found by its slot
// ([`Locked::device`]) at once, and the device lock is taken at the first such call and kept until
// the halves end. It is given back whenever the thread leaves guest code to wait ([`release_direct`],
// from `World::leave_guest`: a contended lock, an event, a sleep), so a thread that waits on main
// never waits for the device lock main holds, and when another thread waits for it the hold is given
// up for the rest of the half (each call then locks as before). The functions called, their arguments and their order are the same as by
// address: the command stream and the model see the same calls.
// ---------------------------------------------------------------------------------------------

thread_local! {
    /// This thread's direct calls: 0 off, 1 on, 2 on and holding the device lock for them, 3 on with the
    /// hold given up for the rest of the half (another thread waited for the device lock).
    static DIRECT: Cell<u8> = const { Cell::new(0) };
    /// The world the held device lock is of (with 2).
    static DIRECT_WORLD: Cell<Option<&'static World>> = const { Cell::new(None) };
    /// The calls this thread made directly (tests).
    static DIRECT_CALLS: Cell<u64> = const { Cell::new(0) };
}

/// `NV_DRAW_DIRECT`: on unless `0`.
fn direct_wanted() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    DIRECT_FORCED.load(Ordering::Relaxed)
        || *ON.get_or_init(|| std::env::var("NV_DRAW_DIRECT").map_or(true, |v| v != "0"))
}

static DIRECT_FORCED: AtomicBool = AtomicBool::new(false);

/// Tests: direct calls on for every run from now on, whatever `NV_DRAW_DIRECT` says.
#[doc(hidden)]
pub fn force_direct_for_tests() {
    DIRECT_FORCED.store(true, Ordering::Relaxed);
}

/// How many device calls this thread has made directly (tests).
#[doc(hidden)]
pub fn direct_calls() -> u64 {
    DIRECT_CALLS.with(Cell::get)
}

/// Whether this thread has direct calls on and holds the device lock for them (tests).
#[doc(hidden)]
pub fn direct_holds() -> bool {
    DIRECT.with(Cell::get) == 2
}

/// Whether this thread has direct calls on, the device lock held for them or not yet (tests: a
/// native section's pass turns them on, `native_draw::pass`).
#[doc(hidden)]
pub fn direct_on_here() -> bool {
    DIRECT.with(Cell::get) != 0
}

/// The world draw's halves begin on `e`'s thread: direct calls on with the switch (stepped threads too, where
/// a call goes by its address with the time slice counted as by the vtable, so a stepped run is unchanged).
/// Answers whether they were turned on here (then [`direct_end`] after the halves).
pub fn direct_begin(_e: &Engine) -> bool {
    if !direct_wanted() || DIRECT.with(Cell::get) != 0 {
        return false;
    }
    DIRECT.with(|d| d.set(1));
    native_look_again();
    true
}

/// The halves ended: the held device lock given back (only when this thread still holds it), direct
/// calls off.
pub fn direct_end() {
    if DIRECT.with(Cell::get) == 2 {
        if let Some(w) = DIRECT_WORLD.with(Cell::get) {
            if w.device.held_here() {
                w.device.unlock();
            }
        }
    }
    DIRECT.with(|d| d.set(0));
    DIRECT_WORLD.with(|d| d.set(None));
    native_look_again();
}

/// One world-draw half's direct calls ([`direct_begin`]), ended ([`direct_end`]) when dropped, also
/// when the half panics: the drawing code's guard (`draw_thread`'s halves, main's and the drawing
/// helper's alike).
pub struct DirectHalf(bool);

impl DirectHalf {
    pub fn begin(e: &Engine) -> DirectHalf {
        DirectHalf(direct_begin(e))
    }
}

impl Drop for DirectHalf {
    fn drop(&mut self) {
        if self.0 {
            direct_end();
        }
    }
}

/// The direct calls' hold given back (this thread is about to wait, or gives the kernel lock up
/// for pure work): only when it is the only hold of the device lock on this thread. Every device
/// call takes the lock again on top of the hold ([`device_call_lock`]), so depth 1 means no device
/// function is running here.
fn release_direct(w: &World) {
    if DIRECT.with(Cell::get) == 2
        && w.device.held_here()
        && w.device.depth.load(Ordering::Relaxed) == 1
    {
        w.device.unlock();
        DIRECT.with(|d| d.set(1));
        native_look_again();
    }
}

/// The device lock for one device call ([`device_call`], [`device_vcall_direct`]), given back when
/// the guard drops: with direct calls on, the half's hold taken or given up first ([`direct_hold`]);
/// then the call's own hold, re-entrant on top of the half's (a depth count when the half holds
/// it), so a nested call never finds depth 1 inside a device function.
#[inline]
fn device_call_lock(e: &Engine, world: &'static World) -> DeviceGuard {
    if DIRECT.with(Cell::get) != 0 {
        direct_hold(e, world);
    }
    if !world.device.held_here() {
        park_here(e);
    }
    world.device.lock(world);
    DeviceGuard(world, std::marker::PhantomData)
}

/// The half's hold of the device lock: taken at its first device call (1 -> 2); given up for the
/// rest of the half (2 -> 3) when another thread waits for the device lock between two calls, so
/// from then on every call locks and unlocks as without direct calls and the waiter gets the
/// lock as it did before them. The next half's [`direct_begin`] starts again at 1.
fn direct_hold(e: &Engine, world: &'static World) {
    match DIRECT.with(Cell::get) {
        1 if !world.device.held_here() => {
            park_here(e);
            world.device.lock(world);
            DIRECT.with(|d| d.set(2));
            DIRECT_WORLD.with(|d| d.set(Some(world)));
            native_look_again();
        }
        2 if world.device.held_here()
            && world.device.depth.load(Ordering::Relaxed) == 1
            && world.device.waiters.load(Ordering::SeqCst) > 0 =>
        {
            world.device.unlock();
            DIRECT.with(|d| d.set(3));
            native_look_again();
        }
        _ => {}
    }
}

/// `this->vtable[slot / 4](args)` for the typed draw code's calls into the Direct3D 9 device: with
/// direct calls on and the slot one of the layer's device functions, that function called at once
/// under the held device lock; otherwise [`Engine::vcall`] (a hooked slot, a diagnostic, no real
/// threads, the switch off).
#[inline]
pub fn device_vcall(e: &mut Engine, this: u32, slot: u32, args: &[u32]) -> Ret {
    if crate::native_draw::ever() {
        if let Some((addr, r)) = native_ready(e, this, slot) {
            if let Some(ret) = native_vcall(e, this, slot, args, addr, r) {
                return ret;
            }
        }
    }
    device_vcall_usual(e, this, slot, args)
}

/// [`device_vcall`] the usual way (no native section's taking).
#[inline]
fn device_vcall_usual(e: &mut Engine, this: u32, slot: u32, args: &[u32]) -> Ret {
    let note = note_device_call(e, this, slot, args);
    if note == Note::Deferred {
        return crate::abi::RetVal::into_ret(0u32);
    }
    let _call = NotedCall::enter(note);
    if DIRECT.with(Cell::get) == 0 || e.diagnosing_direct() {
        return e.vcall(this, slot, args);
    }
    device_vcall_direct(e, this, slot, args)
}

#[inline(never)]
fn device_vcall_direct(e: &mut Engine, this: u32, slot: u32, args: &[u32]) -> Ret {
    let addr = e.mem.u32(e.mem.u32(this).wrapping_add(slot));
    let mut words = [0u32; 16];
    if args.len() >= words.len() || device_slot(addr).is_none() {
        return e.vcall(this, slot, args);
    }
    words[0] = this;
    words[1..=args.len()].copy_from_slice(args);
    DIRECT_CALLS.with(|c| c.set(c.get() + 1));
    // Stepped threads: by its address (the slot read here), the time slice counted as for any call.
    let Some(r) = e.real.as_ref() else {
        return e.call(addr, &words[..=args.len()]);
    };
    let world = r.world;
    let _held = device_call_lock(e, world);
    if world.late_count.load(Ordering::Acquire) != e.real.as_ref().map_or(0, |r| r.late_seen) {
        sync_registered(e);
    }
    // Not one of the device lock's functions (registered otherwise): by address.
    let Some(f) = e.real.as_ref().and_then(|r| r.locked.device(addr)) else {
        drop(_held);
        return e.vcall(this, slot, args);
    };
    if e.counting_calls() {
        crate::call_count::count_direct(e, addr);
    }
    e.call_stack.push(addr);
    let ret = f(e, &words[..=args.len()]);
    e.call_stack.pop();
    ret
}

// ---------------------------------------------------------------------------------------------
// A native section's calls taken at the device entry (`measure\dx9-removal` DESIGN.md F, PR 1.1:
// "routing of the set and draw slots to the context at the device entry"; PR 1.2: the typed draw
// code's values written straight into the recording context).
//
// Inside a section (`crate::native_draw`) whose half holds the device lock (direct calls holding,
// 2), a call of one of the slots the section takes goes from the typed draw code's device
// functions ([`device_typed`], [`device_words`], [`device_vcall`]) straight into the section: the
// layer's direct write for its kind (`native_draw::Direct`) with the call's values as they are,
// or, when that write declines (a load due, a refusal, an object let go of for good), the layer's
// function for the slot ([`native_entry_run`]). Everything the usual way does before that
// function comes to nothing in that state, so it is skipped: the recorder's note (nothing
// watched), the hold's checks (held, nobody waiting, so nothing given up), the lock taken again,
// the late registrations (none since this thread's last look), the words and the function looked
// up by the slot (the same function, its vtable word still the layer's). Anything else (stepped
// threads, a waiter, a diagnostic, a slot replaced by a mod or registered over) goes the usual way,
// so the layer's function, its answer and its effects are those of the usual way.
//
// The conditions that hold for a whole half are looked at once ([`READY`], at the first call after
// any of them changed: a section opened or ended, the half's hold taken, given up or given back,
// the recorder's watch, a registration seen, a test switch), not at every call. Each call tests
// what another thread can change at any time (a waiter, a registration, a diagnostic of the
// engine's) and the slot's vtable word (two memory reads), as before.
// ---------------------------------------------------------------------------------------------

/// [`Ready::state`]: look at the conditions at the next call; not ready (until one changes); ready.
const LOOK: u8 = 0;
const NOT_READY: u8 = 1;
const IS_READY: u8 = 2;

/// This thread's device entry ([`READY`]): what the conditions that hold for a whole half were
/// found to be at the last look.
#[derive(Clone, Copy)]
struct Ready {
    state: u8,
    /// The world's registration count at the look (this thread had taken them all then).
    late: usize,
    /// Where the layer put its device functions ([`DeviceWriter::code`]).
    code: u32,
    /// The slots a section takes (`native_draw::Hooks::own`; a bit for each slot word from 0xb0)
    /// whose registered function was the layer's own at the look.
    own: u128,
    world: Option<&'static World>,
    hooks: Option<&'static crate::native_draw::Hooks>,
    /// The layer's direct writes when on (`native_draw::direct_on`): `native_draw::Hooks::direct`,
    /// or its checked form when `native_draw::check_on` (`native_draw::Hooks::check`).
    direct: Option<&'static crate::native_draw::Direct>,
    /// The typed draw code's writer when on ([`device_writer`]): [`device_typed`] takes a
    /// section's calls only then, as before.
    writer: Option<&'static DeviceWriter>,
}

impl Ready {
    const LOOK: Ready = Ready {
        state: LOOK,
        late: 0,
        code: 0,
        own: 0,
        world: None,
        hooks: None,
        direct: None,
        writer: None,
    };
}

thread_local! {
    /// This thread's device entry, looked at once a half ([`native_look`]).
    static READY: Cell<Ready> = const { Cell::new(Ready::LOOK) };
}

/// Something the device entry's look sums up changed on this thread: looked at again at the next
/// device call.
#[inline]
pub(crate) fn native_look_again() {
    READY.with(|r| r.set(Ready::LOOK));
}

/// The device entry's test of a call of device slot `slot` on `this`: this thread's look (made
/// again first when something changed) found the half ready and the function registered at the
/// slot the layer's own; nobody waits for the device lock; nothing was registered since the look;
/// no per-call diagnostic; the slot's vtable word still the layer's. The slot's address and the
/// look; `None` otherwise (the usual way).
#[inline(always)]
fn native_ready(e: &Engine, this: u32, slot: u32) -> Option<(u32, Ready)> {
    let mut r = READY.with(Cell::get);
    if r.state != IS_READY {
        if r.state == NOT_READY {
            return None;
        }
        r = native_look(e);
        if r.state != IS_READY {
            return None;
        }
    }
    let world = r.world?;
    if r.own & crate::native_draw::slot_bit(slot) == 0
        || world.device.waiters.load(Ordering::SeqCst) != 0
        || e.diagnosing_direct()
        || e.counting_calls()
    {
        return None;
    }
    if world.late_count.load(Ordering::Acquire) != r.late {
        // A registration since the look: the usual way takes it, the next call looks again.
        native_look_again();
        return None;
    }
    // The per-call guard the look stands for (what the usual way's device entry checked at every
    // call before the look): a change that did not look again is caught here in debug builds.
    #[cfg(debug_assertions)]
    native_ready_guard(e, slot, &r, world);
    let addr = e.mem.u32(e.mem.u32(this).wrapping_add(slot));
    (addr == r.code.wrapping_add(slot)).then_some((addr, r))
}

/// Debug builds: the per-call guard the look stands for, at every call [`native_ready`] lets
/// through: the half holds the device lock (direct calls 2), nothing watched, in a section, the
/// device entry's taking on, the look's world the engine's, this thread's registrations those of
/// the look (the same count seen), and the function registered at the slot the layer's own.
#[cfg(debug_assertions)]
fn native_ready_guard(e: &Engine, slot: u32, r: &Ready, world: &'static World) {
    let held = world.device.held_here();
    let direct = DIRECT.with(Cell::get);
    let recording = RECORDING.with(Cell::get);
    let section = crate::native_draw::in_section();
    let entry = crate::native_draw::entry_on();
    let same_world = e
        .real
        .as_ref()
        .is_some_and(|c| std::ptr::eq(c.world, world));
    let late_seen = e.real.as_ref().map(|c| c.late_seen);
    let own = r.hooks.and_then(|h| (h.own)(slot)).is_some_and(|(f, _)| {
        e.real.as_ref().is_some_and(|c| {
            c.locked
                .device(r.code.wrapping_add(slot))
                .is_some_and(|g| crate::abi::same_fn(g, f))
        })
    });
    assert!(
        held && direct == 2
            && recording == 0
            && section
            && entry
            && same_world
            && late_seen == Some(r.late)
            && own,
        "the device entry's look is stale: device lock held here {held}, direct calls {direct}, \
         recorder {recording}, in a section {section}, taking on {entry}, the same world \
         {same_world}, registrations seen {late_seen:?} (at the look {}), the layer's own function \
         at slot {slot:#x} {own}",
        r.late
    );
}

/// The device entry's look ([`READY`]): inside a section, the device entry's taking on, the half
/// holding the device lock, nothing watched, and every registration taken; then which slots a
/// section takes still have the layer's own function registered. Stored for the calls after.
#[cold]
#[inline(never)]
fn native_look(e: &Engine) -> Ready {
    let ready = native_looked(e).unwrap_or(Ready {
        state: NOT_READY,
        ..Ready::LOOK
    });
    READY.with(|c| c.set(ready));
    ready
}

fn native_looked(e: &Engine) -> Option<Ready> {
    if !crate::native_draw::in_section()
        || !crate::native_draw::entry_on()
        || DIRECT.with(Cell::get) != 2
        || RECORDING.with(Cell::get) != 0
    {
        return None;
    }
    let code = DEVICE_WRITER.get()?.code;
    let hooks = crate::native_draw::hooks()?;
    let r = e.real.as_ref()?;
    let world = r.world;
    if !world.device.held_here() || world.late_count.load(Ordering::Acquire) != r.late_seen {
        return None;
    }
    let mut own = 0u128;
    for b in 0..128u32 {
        let slot = 0xb0 + 4 * b;
        let Some((f, _)) = (hooks.own)(slot) else {
            continue;
        };
        if r.locked
            .device(code.wrapping_add(slot))
            .is_some_and(|g| crate::abi::same_fn(g, f))
        {
            own |= 1 << b;
        }
    }
    Some(Ready {
        state: IS_READY,
        late: r.late_seen,
        code,
        own,
        world: Some(world),
        hooks: Some(hooks),
        direct: crate::native_draw::direct_on().then(|| {
            if crate::native_draw::check_on() {
                &hooks.check
            } else {
                &hooks.direct
            }
        }),
        writer: device_writer(),
    })
}

/// The call [`native_ready`] allowed, made by `call`: the device lock one level deeper and the
/// slot's address on the call stack meanwhile, as the usual way keeps them.
#[inline(always)]
fn native_entry_run(e: &mut Engine, addr: u32, call: impl FnOnce(&mut Engine) -> u32) -> Ret {
    let world = e.real.as_ref().expect("checked by native_ready").world;
    // Held here: one level deeper, nothing else.
    world.device.lock(world);
    let _held = DeviceGuard(world, std::marker::PhantomData);
    DIRECT_CALLS.with(|c| c.set(c.get() + 1));
    NATIVE_ENTRY_CALLS.with(|c| c.set(c.get() + 1));
    e.call_stack.push(addr);
    let ret = call(e);
    e.call_stack.pop();
    crate::abi::RetVal::into_ret(ret)
}

/// `D3D_OK`, a direct write's answer.
#[inline(always)]
fn native_ok() -> Ret {
    crate::abi::RetVal::into_ret(0u32)
}

/// [`device_vcall`] of a call [`native_ready`] allowed: written straight in when the slot is one
/// the direct writes take ([`crate::native_draw::DIRECT_SLOTS`]), else (or when the write
/// declines) made through the layer's `native_draw::Hooks::entry`; `None` (nothing done) when the
/// words are not the slot's.
#[inline(never)]
fn native_vcall(
    e: &mut Engine,
    this: u32,
    slot: u32,
    args: &[u32],
    addr: u32,
    r: Ready,
) -> Option<Ret> {
    let h = r.hooks?;
    let (_, words) = (h.own)(slot)?;
    if args.len() != words {
        return None;
    }
    if let Some(d) = r.direct {
        if crate::native_draw::DIRECT_SLOTS & crate::native_draw::slot_bit(slot) != 0
            && crate::native_draw::direct_words(d, e, this, slot, args)
        {
            return Some(native_ok());
        }
    }
    Some(native_entry_run(e, addr, |e| {
        (h.entry)(e, this, slot, args)
    }))
}

thread_local! {
    /// The device calls this thread made through the layer's function at the device entry
    /// ([`native_entry_run`]; the direct writes the layer counts in its section).
    static NATIVE_ENTRY_CALLS: Cell<u64> = const { Cell::new(0) };
}

/// How many device calls this thread made through the layer's function at the device entry inside
/// a native section (the log; tests). The direct writes are counted by the layer.
#[doc(hidden)]
pub fn native_entry_calls() -> u64 {
    NATIVE_ENTRY_CALLS.with(Cell::get)
}

/// [`device_vcall`] of `slot` with `args`, written straight into a native section through
/// `direct` when [`native_ready`] allows it ([`native_vcall`]'s steps with the kind's direct
/// write named by the caller); the usual way otherwise. For the typed draw code's calls of slots
/// the writer ([`DeviceWriter`]) does not have.
#[inline(always)]
fn device_words(
    e: &mut Engine,
    this: u32,
    slot: u32,
    args: &[u32],
    direct: impl FnOnce(&mut Engine, &'static crate::native_draw::Direct) -> bool,
) -> Ret {
    if crate::native_draw::ever() {
        if let Some((addr, r)) = native_ready(e, this, slot) {
            if let Some(h) = r.hooks {
                debug_assert_eq!((h.own)(slot).map(|o| o.1), Some(args.len()));
                if r.direct.is_some_and(|d| direct(e, d)) {
                    return native_ok();
                }
                return native_entry_run(e, addr, |e| (h.entry)(e, this, slot, args));
            }
        }
    }
    device_vcall_usual(e, this, slot, args)
}

/// The platform layer's Direct3D 9 device functions the world draw calls most, as plain Rust
/// functions: the typed draw code's writer (`NV_DRAW_WRITER`, on by default; `=0` sends every call
/// through [`device_vcall`]). Each entry is the function registered at the device slot (the words
/// form, as the vtable reaches it) and the same function taking its arguments as they are.
/// [`device_set_render_state`] and its kin call the second where [`device_vcall`] would have run
/// the first: the same function, the same order, the same locks; only the slot's look-ups and the
/// packing of the arguments into words go.
#[allow(clippy::type_complexity)]
pub struct DeviceWriter {
    /// Where the layer put its device functions: slot byte offset `s`'s at `code + s` (the device's
    /// vtable holds these words while nothing replaced them).
    pub code: u32,
    pub render_state: (AbiFn, fn(&mut Engine, u32, u32, u32) -> u32),
    pub stage_state: (AbiFn, fn(&mut Engine, u32, u32, u32, u32) -> u32),
    pub sampler_state: (AbiFn, fn(&mut Engine, u32, u32, u32, u32) -> u32),
    pub texture: (AbiFn, fn(&mut Engine, u32, u32, u32) -> u32),
    pub stream_source: (AbiFn, fn(&mut Engine, u32, u32, u32, u32, u32) -> u32),
    pub draw_primitive: (AbiFn, fn(&mut Engine, u32, u32, u32, u32) -> u32),
    pub draw_indexed_primitive: (
        AbiFn,
        fn(&mut Engine, u32, u32, u32, u32, u32, u32, u32) -> u32,
    ),
    pub vertex_constants: (AbiFn, fn(&mut Engine, u32, u32, u32, u32) -> u32),
    pub pixel_constants: (AbiFn, fn(&mut Engine, u32, u32, u32, u32) -> u32),
}

static DEVICE_WRITER: std::sync::OnceLock<&'static DeviceWriter> = std::sync::OnceLock::new();

/// `NV_DRAW_WRITER`: 0 not read yet, 1 on, 2 off.
static DEVICE_WRITER_ON: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// The platform layer gives the typed draw code its device functions ([`DeviceWriter`]); the first
/// call wins (the layer is the same for the whole program).
pub fn install_device_writer(writer: &'static DeviceWriter) {
    let _ = DEVICE_WRITER.set(writer);
}

/// The writer when installed and on (`NV_DRAW_WRITER` is not `0`).
#[inline(always)]
fn device_writer() -> Option<&'static DeviceWriter> {
    let w = DEVICE_WRITER.get()?;
    match DEVICE_WRITER_ON.load(Ordering::Relaxed) {
        1 => Some(w),
        2 => None,
        _ => {
            let on = std::env::var("NV_DRAW_WRITER").map_or(true, |v| v != "0");
            DEVICE_WRITER_ON.store(if on { 1 } else { 2 }, Ordering::Relaxed);
            on.then_some(w)
        }
    }
}

/// [`device_vcall`] of `slot` with `args`, the writer's function `pick` names called as `typed`
/// when that call would run it: direct calls on, no diagnostic, the device's vtable word for `slot`
/// still the layer's own (read at every call: a mod that replaced the slot, or anything that
/// patched the vtable, gets the call by its word as before), and the function registered there the
/// layer's (a wrap of ours registered over it gets the call by address as before). Anything else
/// takes [`device_vcall`]'s path. Cost of the tests: two memory reads and a compare for the slot,
/// one pointer compare for the registration. Inside a native section the call is written straight
/// into it through `direct` when [`native_ready`] allows it, or made through `typed` when that
/// write declines ([`native_entry_run`]).
#[inline(always)]
fn device_typed(
    e: &mut Engine,
    this: u32,
    slot: u32,
    args: &[u32],
    pick: fn(&'static DeviceWriter) -> AbiFn,
    typed: impl FnOnce(&mut Engine, &'static DeviceWriter) -> u32,
    direct: impl FnOnce(&mut Engine, &'static crate::native_draw::Direct) -> bool,
) -> Ret {
    if crate::native_draw::ever() {
        if let Some((addr, r)) = native_ready(e, this, slot) {
            if let (Some(w), Some(h)) = (r.writer, r.hooks) {
                // The function the look found registered at the slot is the writer's.
                debug_assert!((h.own)(slot).is_some_and(|o| crate::abi::same_fn(o.0, pick(w))));
                if r.direct.is_some_and(|d| direct(e, d)) {
                    return native_ok();
                }
                return native_entry_run(e, addr, |e| typed(e, w));
            }
        }
    }
    let note = note_device_call(e, this, slot, args);
    if note == Note::Deferred {
        return crate::abi::RetVal::into_ret(0u32);
    }
    let _call = NotedCall::enter(note);
    if DIRECT.with(Cell::get) == 0 || e.diagnosing_direct() {
        return e.vcall(this, slot, args);
    }
    let Some(w) = device_writer() else {
        return device_vcall_direct(e, this, slot, args);
    };
    let addr = e.mem.u32(e.mem.u32(this).wrapping_add(slot));
    if addr != w.code.wrapping_add(slot) || args.len() >= 16 {
        return device_vcall_direct(e, this, slot, args);
    }
    let expect = pick(w);
    let mut words = [0u32; 16];
    words[0] = this;
    words[1..=args.len()].copy_from_slice(args);
    let words = &words[..=args.len()];
    // From here [`device_vcall_direct`]'s steps, with `typed` where it would call `expect`.
    DIRECT_CALLS.with(|c| c.set(c.get() + 1));
    let Some(r) = e.real.as_ref() else {
        return e.call_typed(addr, expect, words, |e| typed(e, w));
    };
    let world = r.world;
    let _held = device_call_lock(e, world);
    if world.late_count.load(Ordering::Acquire) != e.real.as_ref().map_or(0, |r| r.late_seen) {
        sync_registered(e);
    }
    let Some(f) = e.real.as_ref().and_then(|r| r.locked.device(addr)) else {
        drop(_held);
        return e.vcall(this, slot, args);
    };
    if e.counting_calls() {
        crate::call_count::count_direct(e, addr);
    }
    e.call_stack.push(addr);
    let ret = if crate::abi::same_fn(f, expect) {
        crate::abi::RetVal::into_ret(typed(e, w))
    } else {
        f(e, words)
    };
    e.call_stack.pop();
    ret
}

/// `SetRenderState(state, value)` on `device` through the writer ([`device_typed`]).
#[inline]
pub fn device_set_render_state(e: &mut Engine, device: u32, state: u32, value: u32) -> Ret {
    device_typed(
        e,
        device,
        0xe4,
        &[state, value],
        |w| w.render_state.0,
        |e, w| (w.render_state.1)(e, device, state, value),
        |e, d| (d.render_state)(e, device, state, value),
    )
}

/// `SetTextureStageState(stage, kind, value)` on `device` through the writer ([`device_typed`]).
#[inline]
pub fn device_set_stage_state(
    e: &mut Engine,
    device: u32,
    stage: u32,
    kind: u32,
    value: u32,
) -> Ret {
    device_typed(
        e,
        device,
        0x10c,
        &[stage, kind, value],
        |w| w.stage_state.0,
        |e, w| (w.stage_state.1)(e, device, stage, kind, value),
        |e, d| (d.stage_state)(e, device, stage, kind, value),
    )
}

/// `SetSamplerState(sampler, kind, value)` on `device` through the writer ([`device_typed`]).
#[inline]
pub fn device_set_sampler_state(
    e: &mut Engine,
    device: u32,
    sampler: u32,
    kind: u32,
    value: u32,
) -> Ret {
    device_typed(
        e,
        device,
        0x114,
        &[sampler, kind, value],
        |w| w.sampler_state.0,
        |e, w| (w.sampler_state.1)(e, device, sampler, kind, value),
        |e, d| (d.sampler_state)(e, device, sampler, kind, value),
    )
}

/// `SetTexture(sampler, texture)` on `device` through the writer ([`device_typed`]).
#[inline]
pub fn device_set_texture(e: &mut Engine, device: u32, sampler: u32, texture: u32) -> Ret {
    device_typed(
        e,
        device,
        0x104,
        &[sampler, texture],
        |w| w.texture.0,
        |e, w| (w.texture.1)(e, device, sampler, texture),
        |e, d| (d.texture)(e, device, sampler, texture),
    )
}

/// `SetStreamSource(stream, buffer, offset, stride)` on `device` through the writer
/// ([`device_typed`]).
#[inline]
pub fn device_set_stream_source(
    e: &mut Engine,
    device: u32,
    stream: u32,
    buffer: u32,
    offset: u32,
    stride: u32,
) -> Ret {
    device_typed(
        e,
        device,
        0x190,
        &[stream, buffer, offset, stride],
        |w| w.stream_source.0,
        |e, w| (w.stream_source.1)(e, device, stream, buffer, offset, stride),
        |e, d| (d.stream_source)(e, device, stream, buffer, offset, stride),
    )
}

/// `DrawPrimitive(kind, start, count)` on `device` through the writer ([`device_typed`]).
#[inline]
pub fn device_draw_primitive(
    e: &mut Engine,
    device: u32,
    kind: u32,
    start: u32,
    count: u32,
) -> Ret {
    device_typed(
        e,
        device,
        0x144,
        &[kind, start, count],
        |w| w.draw_primitive.0,
        |e, w| (w.draw_primitive.1)(e, device, kind, start, count),
        |e, d| (d.draw)(e, device, kind, start, count),
    )
}

/// `DrawIndexedPrimitive(kind, base vertex, min index, vertices, start index, count)` on `device`
/// through the writer ([`device_typed`]).
#[inline]
#[allow(clippy::too_many_arguments)]
pub fn device_draw_indexed_primitive(
    e: &mut Engine,
    device: u32,
    kind: u32,
    base_vertex: u32,
    min_index: u32,
    vertices: u32,
    start_index: u32,
    count: u32,
) -> Ret {
    device_typed(
        e,
        device,
        0x148,
        &[kind, base_vertex, min_index, vertices, start_index, count],
        |w| w.draw_indexed_primitive.0,
        |e, w| {
            (w.draw_indexed_primitive.1)(
                e,
                device,
                kind,
                base_vertex,
                min_index,
                vertices,
                start_index,
                count,
            )
        },
        |e, d| {
            (d.draw_indexed)(
                e,
                device,
                kind,
                base_vertex,
                min_index,
                vertices,
                start_index,
                count,
            )
        },
    )
}

/// `SetVertexShaderConstantF(start, data, count)` on `device` through the writer
/// ([`device_typed`]): the registers are read at `data`, the address the caller hands over.
#[inline]
pub fn device_set_vertex_constants(
    e: &mut Engine,
    device: u32,
    start: u32,
    data: u32,
    count: u32,
) -> Ret {
    device_typed(
        e,
        device,
        0x178,
        &[start, data, count],
        |w| w.vertex_constants.0,
        |e, w| (w.vertex_constants.1)(e, device, start, data, count),
        |e, d| (d.constants)(e, device, 0, start, data, count),
    )
}

/// The constant set of device slot `slot` (`start, data, count`) on `device`: the float sets
/// (0x178 vertex, 0x1b4 pixel) through the writer, the integer and boolean ones written straight
/// into a native section ([`device_words`]), any other slot by [`device_vcall`].
#[inline]
pub fn device_set_constants(
    e: &mut Engine,
    device: u32,
    slot: u32,
    start: u32,
    data: u32,
    count: u32,
) -> Ret {
    match slot {
        0x178 => device_set_vertex_constants(e, device, start, data, count),
        0x1b4 => device_set_pixel_constants(e, device, start, data, count),
        0x180 | 0x188 | 0x1bc | 0x1c4 => {
            let kind = crate::native_draw::constant_kind(slot).expect("a constant set's slot");
            device_words(e, device, slot, &[start, data, count], |e, d| {
                (d.constants)(e, device, kind, start, data, count)
            })
        }
        _ => device_vcall(e, device, slot, &[start, data, count]),
    }
}

/// `SetPixelShaderConstantF(start, data, count)` on `device` through the writer
/// ([`device_typed`]): the registers are read at `data`, the address the caller hands over.
#[inline]
pub fn device_set_pixel_constants(
    e: &mut Engine,
    device: u32,
    start: u32,
    data: u32,
    count: u32,
) -> Ret {
    device_typed(
        e,
        device,
        0x1b4,
        &[start, data, count],
        |w| w.pixel_constants.0,
        |e, w| (w.pixel_constants.1)(e, device, start, data, count),
        |e, d| (d.constants)(e, device, 3, start, data, count),
    )
}

/// A one-word binding of device slot `slot` on `device`: `SetVertexDeclaration` (0x15c), `SetFVF`
/// (0x164), `SetVertexShader` (0x170), `SetIndices` (0x1a0) or `SetPixelShader` (0x1ac) of
/// `object`, written straight into a native section ([`device_words`]); any other slot by
/// [`device_vcall`]. Outside a section exactly [`device_vcall`].
#[inline]
pub fn device_set_binding(e: &mut Engine, device: u32, slot: u32, object: u32) -> Ret {
    match slot {
        0x15c | 0x164 | 0x170 | 0x1a0 | 0x1ac => {
            device_words(e, device, slot, &[object], |e, d| {
                (d.binding)(e, device, slot, object)
            })
        }
        _ => device_vcall(e, device, slot, &[object]),
    }
}

/// `SetTransform(state, matrix)` on `device` (the matrix read at `matrix`), written straight into
/// a native section ([`device_words`]). Outside a section exactly [`device_vcall`].
#[inline]
pub fn device_set_transform(e: &mut Engine, device: u32, state: u32, matrix: u32) -> Ret {
    device_words(e, device, 0xb0, &[state, matrix], |e, d| {
        (d.transform)(e, device, state, matrix)
    })
}

/// A device call the typed draw code made while this thread's recorder was on
/// ([`device_record_begin`]): the device, the slot (byte offset), the words, and for a call that
/// passes a structure by address (constants, a matrix, a plane, a viewport) from the caller's stack
/// for locals the bytes there as they were at the call and which word held the address (one
/// elsewhere is read again at replay). [`device_replay`] makes it again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceCall {
    pub this: u32,
    pub slot: u32,
    pub args: Vec<u32>,
    pub data: Vec<u8>,
    pub data_arg: Option<usize>,
}

thread_local! {
    /// The calls recorded on this thread while its recorder is on.
    static RECORDED: std::cell::RefCell<Option<Vec<DeviceCall>>> =
        const { std::cell::RefCell::new(None) };
    /// What this thread's device calls and the platform's reaches of the device's state are watched for: the one
    /// test each makes, 0 when nothing is ([`NOTE`], [`WATCH`], [`DEFER`]; set by [`rewatch`] alone).
    static RECORDING: Cell<u32> = const { Cell::new(0) };
    /// Whether the recorder is on ([`device_record_begin`] to [`device_record_end`]), and the pauses in force.
    static RECORD_ON: Cell<bool> = const { Cell::new(false) };
    static RECORD_PAUSES: Cell<u32> = const { Cell::new(0) };
    /// The recorder's pauses when a build's setter or camera call began to be watched ([`device_leaf_watch`]).
    static LEAF_WATCH: Cell<Option<u32>> = const { Cell::new(None) };
    /// How deep this thread is in device calls the recorder noted.
    static IN_CALL: Cell<u32> = const { Cell::new(0) };
    /// How deep this thread is in the typed draw code's device calls made while [`WATCH`] is on.
    static IN_TYPED: Cell<u32> = const { Cell::new(0) };
    /// Whether the device's state was reached outside a noted call while the recorder was on (a call it cannot
    /// make again: [`note_device_state`]).
    static UNSEEN: Cell<bool> = const { Cell::new(false) };
    /// Whether, inside a watched setter or camera call of a build, the device's state was reached outside the typed
    /// draw code's device calls ([`device_leaf_unseen`]).
    static LEAF_UNSEEN: Cell<bool> = const { Cell::new(false) };
}

/// [`RECORDING`]'s bits: the recorder notes the calls (on, not paused); a build's setter or camera call is watched
/// ([`device_leaf_watch`]); the calls are deferred ([`device_defer_begin`]).
const NOTE: u32 = 1;
const WATCH: u32 = 2;
const DEFER: u32 = 4;

/// [`RECORDING`] from the states it sums up.
fn rewatch() {
    let on = RECORD_ON.with(Cell::get);
    let pauses = RECORD_PAUSES.with(Cell::get);
    let mut word = 0;
    if on && pauses == 0 {
        word |= NOTE;
    }
    if on && LEAF_WATCH.with(Cell::get) == Some(pauses) {
        word |= WATCH;
    }
    if DEFER_ON.with(Cell::get) {
        word |= DEFER;
    }
    RECORDING.with(|r| r.set(word));
    native_look_again();
}

/// Starts this thread's device call recorder (the kept draw records' build, the typed draw code):
/// every call through [`device_vcall`] and the writer's functions is noted until
/// [`device_record_end`]. Starting it again drops what it held.
pub fn device_record_begin() {
    IN_CALL.with(|c| c.set(0));
    IN_TYPED.with(|c| c.set(0));
    UNSEEN.with(|u| u.set(false));
    LEAF_UNSEEN.with(|u| u.set(false));
    RECORDED.with(|r| *r.borrow_mut() = Some(Vec::new()));
    RECORD_PAUSES.with(|p| p.set(0));
    LEAF_WATCH.with(|w| w.set(None));
    RECORD_ON.with(|o| o.set(true));
    rewatch();
}

/// Ends this thread's recorder: the calls noted, in order.
pub fn device_record_end() -> Vec<DeviceCall> {
    RECORD_ON.with(|o| o.set(false));
    RECORD_PAUSES.with(|p| p.set(0));
    LEAF_WATCH.with(|w| w.set(None));
    rewatch();
    RECORDED.with(|r| r.borrow_mut().take()).unwrap_or_default()
}

/// Pauses (`true`) or resumes (`false`) this thread's recorder; pauses nest. Nothing without it.
pub fn device_record_pause(pause: bool) {
    if !RECORD_ON.with(Cell::get) {
        return;
    }
    RECORD_PAUSES.with(|p| {
        p.set(if pause {
            p.get() + 1
        } else {
            p.get().saturating_sub(1)
        });
    });
    rewatch();
}

/// A build's setter or camera call (the kept draw records' kept calls, which the recorder does not note) begins
/// (`true`) or ends: while it runs, at the recorder's pauses of its start (a hook pausing again inside it is not
/// watched), the device's state reached outside the typed draw code's device calls (a call by the vtable from
/// translated code) is noted for [`device_leaf_unseen`]. Nothing without the recorder.
pub fn device_leaf_watch(on: bool) {
    if !RECORD_ON.with(Cell::get) {
        return;
    }
    let pauses = RECORD_PAUSES.with(Cell::get);
    LEAF_WATCH.with(|w| w.set(on.then_some(pauses)));
    rewatch();
}

/// Whether, since [`device_record_begin`], a watched setter or camera call ([`device_leaf_watch`]) reached the
/// device's state outside the typed draw code's device calls: a replay could not defer that reach
/// ([`device_defer_begin`]).
pub fn device_leaf_unseen() -> bool {
    LEAF_UNSEEN.with(Cell::get)
}

/// The word of a device call that is the address of a structure, and the structure's bytes:
/// `Set{Vertex,Pixel}ShaderConstant{F,I,B}` (16, 16 and 4 bytes a register), `SetTransform` (a
/// matrix), `SetClipPlane` (a plane), `SetViewport`, `SetMaterial`, `SetLight`.
pub fn device_structure(slot: u32, args: &[u32]) -> Option<(usize, u32)> {
    let count = |i: usize| args.get(i).copied().unwrap_or(0);
    match slot {
        0x178 | 0x180 | 0x1b4 | 0x1bc => Some((1, count(2).saturating_mul(16))),
        0x188 | 0x1c4 => Some((1, count(2).saturating_mul(4))),
        0xb0 => Some((1, 64)),
        0xdc => Some((1, 16)),
        0xbc => Some((0, 24)),
        0xc4 => Some((0, 68)),
        0xcc => Some((1, 104)),
        _ => None,
    }
}

/// What became of a device call at its start ([`note_device_call`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Note {
    /// Nothing watched: made as ever.
    Plain,
    /// Noted by the recorder: made, one of the draw's own calls.
    Noted,
    /// Made inside a watched setter or camera call of a build ([`WATCH`]).
    Typed,
    /// Deferred ([`device_defer_begin`]): not made now.
    Deferred,
}

/// Notes a device call when this thread's recorder is on, or defers it (one thread-local test when nothing is
/// watched); answers what became of it.
#[inline(always)]
fn note_device_call(e: &mut Engine, this: u32, slot: u32, args: &[u32]) -> Note {
    let watched = RECORDING.with(Cell::get);
    if watched != 0 {
        return note_device_call_slow(e, this, slot, args, watched);
    }
    Note::Plain
}

/// A device call running ([`IN_CALL`], or [`IN_TYPED`], one deeper while it does).
struct NotedCall(Note);

impl NotedCall {
    #[inline(always)]
    fn enter(note: Note) -> NotedCall {
        match note {
            Note::Noted => IN_CALL.with(|c| c.set(c.get() + 1)),
            Note::Typed => IN_TYPED.with(|c| c.set(c.get() + 1)),
            Note::Plain | Note::Deferred => {}
        }
        NotedCall(note)
    }
}

impl Drop for NotedCall {
    #[inline(always)]
    fn drop(&mut self) {
        match self.0 {
            Note::Noted => IN_CALL.with(|c| c.set(c.get().saturating_sub(1))),
            Note::Typed => IN_TYPED.with(|c| c.set(c.get().saturating_sub(1))),
            Note::Plain | Note::Deferred => {}
        }
    }
}

/// Whether this thread is inside a device call the recorder noted ([`device_record_begin`]) or a
/// record's replay makes again ([`device_replay`]): the draw's own calls, whose commands
/// [`crate::draw_items`] may hold. One thread-local read.
#[inline(always)]
pub fn in_noted_call() -> bool {
    IN_CALL.with(Cell::get) != 0
}

/// Tests: `f` as inside a noted device call ([`in_noted_call`]).
#[doc(hidden)]
pub fn as_noted_call_for_tests<R>(f: impl FnOnce() -> R) -> R {
    let _call = NotedCall::enter(Note::Noted);
    f()
}

/// The platform layer reached the device's state (every device function and the resources' do): with the recorder
/// on and outside a call it noted, that is a call it could not make again (a device call by the vtable from
/// translated code, a buffer's `Lock`), noted for [`device_record_unseen`]. One thread-local test otherwise.
#[inline(always)]
pub fn note_device_state() {
    let watched = RECORDING.with(Cell::get);
    if watched != 0 {
        note_device_state_slow(watched);
    }
}

/// [`note_device_state`] while something is watched: a reach outside a noted call while the recorder notes; one
/// outside the typed draw code's device calls inside a watched setter or camera call ([`device_leaf_unseen`]); any
/// reach while calls are deferred (it went to the device before the calls deferred so far: [`Deferral::Missed`]).
#[cold]
#[inline(never)]
fn note_device_state_slow(watched: u32) {
    let in_call = IN_CALL.with(Cell::get) != 0;
    if watched & NOTE != 0 && !in_call {
        UNSEEN.with(|u| u.set(true));
    }
    if watched & WATCH != 0 && !in_call && IN_TYPED.with(Cell::get) == 0 {
        LEAF_UNSEEN.with(|u| u.set(true));
    }
    if watched & DEFER != 0 {
        DEFER_HOW.with(|h| h.set(Deferral::Missed));
    }
}

/// Whether, since [`device_record_begin`], the device's state was reached outside the calls the recorder noted
/// ([`note_device_state`]): what it recorded is then not all the device got.
pub fn device_record_unseen() -> bool {
    UNSEEN.with(Cell::get)
}

#[cold]
#[inline(never)]
fn note_device_call_slow(
    e: &mut Engine,
    this: u32,
    slot: u32,
    args: &[u32],
    mut watched: u32,
) -> Note {
    if watched & DEFER != 0 {
        let own = IN_CALL.with(Cell::get) != 0;
        if defer(e, this, slot, args, own, None) {
            return Note::Deferred;
        }
        // Not deferrable: what was deferred was made just now, and this call is made after it.
        watched = RECORDING.with(Cell::get);
    }
    if watched & NOTE != 0 {
        note_call(e, this, slot, args);
        return Note::Noted;
    }
    if watched & WATCH != 0 {
        return Note::Typed;
    }
    Note::Plain
}

/// The recorder's note of a device call ([`note_device_call`]).
fn note_call(e: &Engine, this: u32, slot: u32, args: &[u32]) {
    // A structure on the caller's stack for locals is gone by replay time: its bytes are kept. One elsewhere (the
    // shader statics, an object) is read again where it is at replay, as the call would read it then.
    let (data_arg, data) = match device_structure(slot, args) {
        Some((i, len))
            if args.get(i).is_some_and(|&p| p != 0 && e.in_locals(p)) && len <= 0x4000 =>
        {
            let mut bytes = vec![0u8; len as usize];
            if e.mem.try_read(args[i], &mut bytes).is_err() {
                bytes.clear();
            }
            (Some(i), bytes)
        }
        _ => (None, Vec::new()),
    };
    let call = DeviceCall {
        this,
        slot,
        args: args.to_vec(),
        data,
        data_arg,
    };
    RECORDED.with(|r| {
        if let Some(v) = r.borrow_mut().as_mut() {
            // Its place among the writes the store log notes meanwhile, when one is on.
            e.mem.store_log_mark(DEVICE_CALL_MARK, v.len() as u32);
            v.push(call);
        }
    });
}

/// The store log mark ([`crate::mem::Mem::store_log_mark`]) a recorded device call leaves, its index in
/// the recorder's list as the mark's bytes.
pub const DEVICE_CALL_MARK: u32 = 0;

/// Makes a recorded device call again ([`DeviceCall`]): a structure it passed by address from a
/// local copy of its bytes; through the writer's function for the slots it has, else
/// [`device_vcall`]. Its answer.
pub fn device_replay(e: &mut Engine, call: &DeviceCall) -> Ret {
    // Deferred ([`device_defer_begin`]) with its kept bytes, no copy to the stack first.
    if RECORDING.with(Cell::get) & DEFER != 0 {
        let kept = call
            .data_arg
            .filter(|_| !call.data.is_empty())
            .map(|_| call.data.as_slice());
        if defer(e, call.this, call.slot, &call.args, true, kept) {
            return crate::abi::RetVal::into_ret(0u32);
        }
    }
    // The draw's own call again: its commands are the draw's, as at the build ([`in_noted_call`]).
    let _call = NotedCall::enter(Note::Noted);
    match call.data_arg {
        // The words copied to a stack array (no allocation a call), the structure's address in its word.
        Some(i) if !call.data.is_empty() && call.args.len() <= 16 => {
            e.with_stack(call.data.len() as u32, |e, local| {
                e.mem.write(local.addr(), &call.data);
                let mut words = [0u32; 16];
                let args = &mut words[..call.args.len()];
                args.copy_from_slice(&call.args);
                args[i] = local.addr();
                device_call_by_slot(e, call.this, call.slot, args)
            })
        }
        Some(i) if !call.data.is_empty() => e.with_stack(call.data.len() as u32, |e, local| {
            e.mem.write(local.addr(), &call.data);
            let mut args = call.args.clone();
            args[i] = local.addr();
            device_call_by_slot(e, call.this, call.slot, &args)
        }),
        _ => device_call_by_slot(e, call.this, call.slot, &call.args),
    }
}

/// A device call by its slot: the writer's function where it has one, else [`device_vcall`].
fn device_call_by_slot(e: &mut Engine, this: u32, slot: u32, a: &[u32]) -> Ret {
    let w = |i: usize| a.get(i).copied().unwrap_or(0);
    match (slot, a.len()) {
        (0xe4, 2) => device_set_render_state(e, this, w(0), w(1)),
        (0x10c, 3) => device_set_stage_state(e, this, w(0), w(1), w(2)),
        (0x114, 3) => device_set_sampler_state(e, this, w(0), w(1), w(2)),
        (0x104, 2) => device_set_texture(e, this, w(0), w(1)),
        (0x190, 4) => device_set_stream_source(e, this, w(0), w(1), w(2), w(3)),
        (0x144, 3) => device_draw_primitive(e, this, w(0), w(1), w(2)),
        (0x148, 6) => device_draw_indexed_primitive(e, this, w(0), w(1), w(2), w(3), w(4), w(5)),
        (0x178 | 0x1b4, 3) => device_set_constants(e, this, slot, w(0), w(1), w(2)),
        _ => device_vcall(e, this, slot, a),
    }
}

// Deferred device calls (the kept draw records' patched items, `crate::draw_items::patched`).
//
// While a record's patched replay runs ([`device_defer_begin`] to [`device_defer_end`]), the typed draw code's device
// calls are not made: each is kept, in order, with the bytes of the structure it passes (registers, a plane), and
// answers `D3D_OK` at once. At the record's draw the platform layer either takes them all at once (one update of its
// model and one patched item) or the caller makes them, in their order, as they would have been made
// ([`device_deferred_make`]). A call that cannot be deferred (not a state set, a constant upload or a draw: one whose
// answer or effect the caller could read) makes the calls kept so far, then itself, and ends the deferral
// ([`Deferral::Made`]); a reach of the device's state outside the calls (a call by the vtable from translated code)
// is noted ([`Deferral::Missed`]).
// ---------------------------------------------------------------------------------------------

/// One deferred device call ([`Deferred`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeferredCall {
    pub this: u32,
    /// The vtable slot (byte offset).
    pub slot: u32,
    args: [u32; 6],
    len: u8,
    /// Its structure's bytes in [`Deferred`]'s: from, length.
    data: (u32, u32),
    /// One of the draw's own calls (a record's device call made again), not a setter's or a camera set-up's.
    pub own: bool,
}

impl DeferredCall {
    /// Its words as the device function takes them (a structure's word the caller's address).
    pub fn args(&self) -> &[u32] {
        &self.args[..usize::from(self.len)]
    }
}

/// The device calls deferred on this thread ([`device_defer_begin`]), in order, and the bytes of their structures.
#[derive(Default)]
pub struct Deferred {
    calls: Vec<DeferredCall>,
    bytes: Vec<u8>,
    mark: usize,
}

impl Deferred {
    /// Each call with its structure's bytes (registers, a plane; empty for none).
    pub fn calls(&self) -> impl Iterator<Item = (&DeferredCall, &[u8])> + Clone + '_ {
        self.calls.iter().map(|c| {
            let from = c.data.0 as usize;
            (c, &self.bytes[from..from + c.data.1 as usize])
        })
    }

    pub fn len(&self) -> usize {
        self.calls.len()
    }

    pub fn is_empty(&self) -> bool {
        self.calls.is_empty()
    }

    /// How many calls came before [`device_defer_mark`] (all when it was not called).
    pub fn mark(&self) -> usize {
        self.mark
    }
}

/// How a deferral ended ([`device_defer_end`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deferral {
    /// Every call kept: the platform layer may take them; else [`device_deferred_make`].
    Kept,
    /// A call that cannot be deferred came: the calls kept before it were made then, and every call after it.
    Made,
    /// The device's state was reached outside the calls while some were kept: that reach came before them.
    Missed,
}

thread_local! {
    /// True between [`device_defer_begin`] and [`device_defer_end`] while no call ended the deferral.
    static DEFER_ON: Cell<bool> = const { Cell::new(false) };
    static DEFER_HOW: Cell<Deferral> = const { Cell::new(Deferral::Kept) };
    static DEFERRED: std::cell::RefCell<Deferred> = const {
        std::cell::RefCell::new(Deferred {
            calls: Vec::new(),
            bytes: Vec::new(),
            mark: 0,
        })
    };
}

/// Whether a call (slot, words) can be deferred: the state sets a draw's set-up makes (render, stage and sampler
/// states, a texture, the declaration or FVF, shaders, a stream source, the indices, a clip plane), the constant
/// uploads, and the draws; nothing the caller reads an answer or a result of.
fn deferrable(slot: u32, args: &[u32]) -> bool {
    matches!(
        (slot, args.len()),
        (0xe4, 2)
            | (0x10c, 3)
            | (0x114, 3)
            | (0x104, 2)
            | (0x15c, 1)
            | (0x164, 1)
            | (0x170, 1)
            | (0x1ac, 1)
            | (0x190, 4)
            | (0x1a0, 1)
            | (0x144, 3)
            | (0x148, 6)
            | (0x178 | 0x180 | 0x188 | 0x1b4 | 0x1bc | 0x1c4, 3)
            | (0xdc, 2)
    )
}

/// The most structure bytes one deferred call keeps (as the recorder).
const DEFER_MOST_BYTES: u32 = 0x4000;

/// This thread's device calls deferred from here ([`Deferred`]) until [`device_defer_end`]; the list starts empty.
pub fn device_defer_begin() {
    DEFERRED.with(|d| {
        let mut d = d.borrow_mut();
        d.calls.clear();
        d.bytes.clear();
        d.mark = 0;
    });
    DEFER_HOW.with(|h| h.set(Deferral::Kept));
    DEFER_ON.with(|o| o.set(true));
    rewatch();
}

/// The calls deferred so far came before the mark ([`Deferred::mark`]).
pub fn device_defer_mark() {
    DEFERRED.with(|d| {
        let mut d = d.borrow_mut();
        d.mark = d.calls.len();
    });
}

/// The deferral ends: how ([`Deferral`]). The calls kept stay for [`with_deferred`] and [`device_deferred_make`].
pub fn device_defer_end() -> Deferral {
    DEFER_ON.with(|o| o.set(false));
    rewatch();
    DEFER_HOW.with(Cell::get)
}

/// Whether this thread defers its device calls now.
pub fn device_deferring() -> bool {
    DEFER_ON.with(Cell::get)
}

/// `f` with this thread's deferred calls.
pub fn with_deferred<R>(f: impl FnOnce(&Deferred) -> R) -> R {
    DEFERRED.with(|d| f(&d.borrow()))
}

/// Keeps a device call while deferring ([`note_device_call`], [`device_replay`]: `kept` the structure's bytes the
/// record kept, else they are read where the call passes them, as the call would read them now). False when it
/// cannot be deferred: then the calls kept so far have just been made and the deferral has ended
/// ([`Deferral::Made`]), so the caller makes this one after them.
fn defer(
    e: &mut Engine,
    this: u32,
    slot: u32,
    args: &[u32],
    own: bool,
    kept: Option<&[u8]>,
) -> bool {
    let ok = deferrable(slot, args)
        && DEFERRED.with(|d| {
            let mut d = d.borrow_mut();
            let d = &mut *d;
            let from = d.bytes.len();
            if let Some((i, len)) = device_structure(slot, args) {
                match kept {
                    Some(bytes) if bytes.len() == len as usize => d.bytes.extend_from_slice(bytes),
                    Some(_) => return false,
                    None => {
                        let at = args[i];
                        if at == 0 || len > DEFER_MOST_BYTES {
                            return false;
                        }
                        d.bytes.resize(from + len as usize, 0);
                        if e.mem.try_read(at, &mut d.bytes[from..]).is_err() {
                            d.bytes.truncate(from);
                            return false;
                        }
                    }
                }
            }
            let mut words = [0u32; 6];
            words[..args.len()].copy_from_slice(args);
            d.calls.push(DeferredCall {
                this,
                slot,
                args: words,
                len: args.len() as u8,
                data: (from as u32, (d.bytes.len() - from) as u32),
                own,
            });
            true
        });
    if !ok {
        DEFER_ON.with(|o| o.set(false));
        DEFER_HOW.with(|h| {
            if h.get() == Deferral::Kept {
                h.set(Deferral::Made);
            }
        });
        rewatch();
        device_deferred_make(e);
    }
    ok
}

/// Makes this thread's deferred calls, in their order, as they would have been made (a structure from a copy of its
/// bytes on the stack, the draw's own calls as a record's calls again: [`in_noted_call`]); the list is emptied. Only
/// with the deferral ended.
pub fn device_deferred_make(e: &mut Engine) {
    let mut d = DEFERRED.with(|d| std::mem::take(&mut *d.borrow_mut()));
    for (c, bytes) in d.calls() {
        let _call = NotedCall::enter(if c.own { Note::Noted } else { Note::Plain });
        match device_structure(c.slot, c.args()) {
            Some((i, _)) => e.with_stack(bytes.len().max(4) as u32, |e, local| {
                e.mem.write(local.addr(), bytes);
                let mut words = c.args;
                words[i] = local.addr();
                device_call_by_slot(e, c.this, c.slot, &words[..usize::from(c.len)]);
            }),
            None => {
                device_call_by_slot(e, c.this, c.slot, c.args());
            }
        }
    }
    // The buffers back, emptied, for the next deferral (no allocation a replay).
    d.calls.clear();
    d.bytes.clear();
    d.mark = 0;
    DEFERRED.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.calls.is_empty() {
            *slot = d;
        }
    });
}

/// The world draw's hold of the device lock with real threads (`NV_DRAW_DIRECT`): what a wait, a
/// waiting thread, the half's end, a panic and a nested call do to it. Each device call here is
/// [`device_call_lock`], the locking every direct device call goes through. Every wait is bounded:
/// a thread that does not get the lock in time fails the test, never hangs it.
#[cfg(test)]
mod direct_tests {
    use super::tests::engine_with_imports;
    use super::*;
    use crate::args;
    use std::sync::mpsc;

    const TIMEOUT: Duration = Duration::from_secs(5);

    fn real_engine() -> (Engine, &'static World, impl Fn(&str) -> u32) {
        let (mut e, slot) = engine_with_imports();
        start(&mut e).expect("real threads on");
        force_direct_for_tests();
        let world = e.real.as_ref().expect("real threads").world;
        (e, world, slot)
    }

    /// One device call with the half's hold: the lock taken again for it and given back.
    fn device_call_here(e: &Engine, world: &'static World) {
        let _call = device_call_lock(e, world);
        assert_eq!(
            world.device.depth.load(Ordering::Relaxed),
            2,
            "the call on top of the half's hold"
        );
    }

    /// The call after a thread began waiting: the hold given up before it, the call under its own
    /// lock only.
    fn device_call_after_waiter(e: &Engine, world: &'static World) {
        let _call = device_call_lock(e, world);
        assert_eq!(
            world.device.depth.load(Ordering::Relaxed),
            1,
            "its own lock only"
        );
    }

    /// A thread that takes the device lock once; answers on the channel when it has it.
    fn device_taker(world: &'static World) -> (mpsc::Receiver<()>, std::thread::JoinHandle<()>) {
        let (tx, rx) = mpsc::channel();
        let h = std::thread::spawn(move || {
            world.device.lock(world);
            let _ = tx.send(());
            world.device.unlock();
        });
        (rx, h)
    }

    /// Until a thread waits for the device lock (bounded).
    fn until_waiting(world: &World) -> bool {
        let deadline = std::time::Instant::now() + TIMEOUT;
        while world.device.waiters.load(Ordering::SeqCst) == 0 {
            if std::time::Instant::now() > deadline {
                return false;
            }
            std::thread::yield_now();
        }
        true
    }

    /// The half's first device call takes the hold, and it is kept over the calls after it.
    #[test]
    fn the_first_device_call_takes_the_hold_and_keeps_it() {
        let (e, world, _) = real_engine();
        assert!(direct_begin(&e));
        assert!(!direct_holds());
        device_call_here(&e, world);
        assert!(direct_holds() && world.device.held_here());
        device_call_here(&e, world);
        device_call_here(&e, world);
        assert!(direct_holds(), "kept with nobody waiting");
        assert_eq!(world.device.depth.load(Ordering::Relaxed), 1);
        direct_end();
        assert!(!direct_holds() && !device_lock_held(&e));
    }

    /// A Sleep in the half gives the hold back, so another thread gets the device lock while main
    /// sleeps; the next half's first device call takes it again.
    #[test]
    fn a_sleep_gives_the_hold_back() {
        let (mut e, world, slot) = real_engine();
        assert!(direct_begin(&e));
        device_call_here(&e, world);
        device_call_here(&e, world);
        assert!(direct_holds());
        let (got, taker) = device_taker(world);
        let waiting = until_waiting(world);
        e.call(slot("Sleep"), &args![20u32]);
        let in_time = got.recv_timeout(TIMEOUT).is_ok();
        let after = direct_holds();
        direct_end();
        taker.join().expect("the other thread");
        assert!(waiting, "the other thread waits for the device lock");
        assert!(
            in_time,
            "the other thread got the device lock during main's sleep"
        );
        assert!(!after, "given back by the sleep");
        assert!(direct_begin(&e));
        device_call_here(&e, world);
        assert!(direct_holds(), "taken again at the next half's first call");
        direct_end();
        assert!(!device_lock_held(&e));
    }

    /// Main waiting for the kernel lock another thread holds gives the hold back: a third thread
    /// gets the device lock, and only then does the kernel lock's holder let it go.
    #[test]
    fn waiting_for_the_kernel_lock_gives_the_hold_back() {
        let (e, world, _) = real_engine();
        let kernel_depth = world.kernel.release_all();
        assert!(direct_begin(&e));
        device_call_here(&e, world);
        device_call_here(&e, world);
        assert!(direct_holds());
        let (go_tx, go_rx) = mpsc::channel::<()>();
        let (held_tx, held_rx) = mpsc::channel::<()>();
        let holder = std::thread::spawn(move || {
            world.kernel.lock(world);
            let _ = held_tx.send(());
            // Until the device lock reached the third thread (or the time is up).
            let reached = go_rx.recv_timeout(TIMEOUT).is_ok();
            world.kernel.unlock();
            reached
        });
        held_rx
            .recv_timeout(TIMEOUT)
            .expect("the kernel lock taken");
        let (got, taker) = device_taker(world);
        let waiting = until_waiting(world);
        let forward = std::thread::spawn(move || {
            if got.recv_timeout(TIMEOUT).is_ok() {
                let _ = go_tx.send(());
            }
        });
        // Contended: main leaves guest code to wait for it.
        world.kernel.lock(world);
        let reached = holder.join().expect("the kernel lock's holder");
        let after = direct_holds();
        world.kernel.unlock();
        direct_end();
        forward.join().expect("the forwarder");
        taker.join().expect("the other thread");
        world.kernel.take_again(world, kernel_depth);
        assert!(waiting, "the third thread waits for the device lock");
        assert!(
            reached,
            "the device lock reached the third thread while main waited"
        );
        assert!(!after, "given back by the wait");
    }

    /// A thread that waits for the device lock gets it at main's next device call: the hold is
    /// given up for the rest of the half, and main's later calls in it lock per call.
    #[test]
    fn a_waiting_thread_gets_the_device_lock_at_the_next_call() {
        let (e, world, _) = real_engine();
        assert!(direct_begin(&e));
        device_call_here(&e, world);
        device_call_here(&e, world);
        assert!(direct_holds());
        let (got, taker) = device_taker(world);
        let waiting = until_waiting(world);
        device_call_after_waiter(&e, world);
        let in_time = got.recv_timeout(TIMEOUT).is_ok();
        let given_up = !direct_holds();
        // Later calls of the half still work, each under its own lock, and the hold is not taken
        // again in this half.
        let mut per_call = true;
        for _ in 0..3 {
            let _call = device_call_lock(&e, world);
            per_call &= world.device.held_here() && world.device.depth.load(Ordering::Relaxed) == 1;
        }
        let again = direct_holds();
        let held_after = world.device.held_here();
        direct_end();
        taker.join().expect("the other thread");
        assert!(waiting, "the other thread waits for the device lock");
        assert!(in_time, "the other thread got the device lock");
        assert!(given_up, "the hold given up for the rest of the half");
        assert!(per_call, "later calls lock per call");
        assert!(!again && !held_after, "not taken again in this half");
        assert!(direct_begin(&e));
        device_call_here(&e, world);
        assert!(direct_holds(), "the next half takes it again");
        direct_end();
        assert!(!device_lock_held(&e));
    }

    /// The half's end gives the hold back, and so does a panic inside the half (the drawing code's
    /// guard, [`DirectHalf`]), also with a device call's lock taken when it panics.
    #[test]
    fn the_end_and_a_panic_give_the_device_lock_back() {
        let (e, world, _) = real_engine();
        assert!(direct_begin(&e));
        device_call_here(&e, world);
        assert!(device_lock_held(&e));
        direct_end();
        let after_end = (
            device_lock_held(&e),
            world.device.depth.load(Ordering::Relaxed),
        );
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _half = DirectHalf::begin(&e);
            device_call_here(&e, world);
            let _call = device_call_lock(&e, world);
            panic!("in the half");
        }));
        let after_panic = (
            device_lock_held(&e),
            direct_holds(),
            world.device.depth.load(Ordering::Relaxed),
        );
        // Bounded either way: another thread takes it at once, or the test fails.
        let free = if after_end.0 || after_panic.0 {
            world.device.release_all();
            false
        } else {
            let (got, taker) = device_taker(world);
            let free = got.recv_timeout(TIMEOUT).is_ok();
            taker.join().expect("the other thread");
            free
        };
        assert_eq!(after_end, (false, 0), "after the end");
        assert!(caught.is_err());
        assert_eq!(after_panic, (false, false, 0), "after a panic in the half");
        assert!(free, "free for another thread");
        // A second end is harmless.
        direct_end();
        assert!(!device_lock_held(&e));
    }

    /// A device call made inside a device function keeps the lock, even with a thread waiting, and
    /// a wait's release there leaves it held; the hold is given up only between calls.
    #[test]
    fn a_nested_device_call_does_not_give_the_lock_away() {
        let (e, world, _) = real_engine();
        assert!(direct_begin(&e));
        device_call_here(&e, world);
        let (waiting, got, taker, inner_held, outer_held, released_inside) = {
            // The outer device function runs; a thread begins to wait while it does.
            let _outer = device_call_lock(&e, world);
            let (got, taker) = device_taker(world);
            let waiting = until_waiting(world);
            let inner_held = {
                let _inner = device_call_lock(&e, world);
                world.device.held_here() && direct_holds()
            };
            release_direct(world);
            let released_inside = !world.device.held_here();
            let outer_held = world.device.held_here() && direct_holds();
            (waiting, got, taker, inner_held, outer_held, released_inside)
        };
        let not_yet = got.try_recv().is_err();
        // Between calls: given up.
        device_call_after_waiter(&e, world);
        let in_time = got.recv_timeout(TIMEOUT).is_ok();
        direct_end();
        taker.join().expect("the other thread");
        assert!(waiting, "the other thread waits");
        assert!(inner_held, "held through the nested call");
        assert!(
            outer_held && !released_inside,
            "held through the outer function"
        );
        assert!(
            not_yet,
            "the waiter did not get it inside the device function"
        );
        assert!(in_time, "the waiter got it after");
        assert!(!device_lock_held(&e));
    }

    /// Work without the kernel lock in the half gives the hold back first, so the kernel lock is
    /// released as without direct calls and another thread takes it meanwhile.
    #[test]
    fn work_without_the_kernel_lock_in_the_half_releases_it() {
        let (e, world, _) = real_engine();
        assert!(world.kernel.held_here(), "start returns holding it");
        assert!(direct_begin(&e));
        device_call_here(&e, world);
        assert!(direct_holds());
        let (tx, rx) = mpsc::channel::<()>();
        let other = std::thread::spawn(move || {
            world.kernel.lock(world);
            let _ = tx.send(());
            world.kernel.unlock();
        });
        let (released, took) = without_kernel_lock(&e, || {
            (!world.kernel.held_here(), rx.recv_timeout(TIMEOUT).is_ok())
        });
        let after = direct_holds();
        direct_end();
        let depth = if took {
            Holds::default()
        } else {
            // Let the other thread finish before failing.
            world.kernel.release_all()
        };
        other.join().expect("the other thread");
        world.kernel.take_again(world, depth);
        assert!(released, "the kernel lock given back for the work");
        assert!(took, "another thread took the kernel lock meanwhile");
        assert!(!after, "the hold given back first");
        assert!(world.kernel.held_here(), "the kernel lock taken back");
    }
}

/// The kept draw records' device recorder ([`device_record_begin`]; review of #1108).
#[cfg(test)]
mod recorder_tests {
    use super::*;

    thread_local! {
        /// Where the test device's `SetTransform` copies the matrix it was given.
        static SEEN: Cell<u32> = const { Cell::new(0) };
    }

    /// TEST DATA: a device's `SetTransform(state, matrix)` (`this` first): copies the 16 words at `matrix` to
    /// [`SEEN`], and notes that it reached the device's state as the platform's functions do.
    fn set_transform(e: &mut Engine, a: &[u32]) -> Ret {
        note_device_state();
        let matrix = a.last().copied().unwrap_or(0);
        let seen = SEEN.with(Cell::get);
        for i in 0..16 {
            let w = e.mem.u32(matrix + 4 * i);
            e.mem.set_u32(seen + 4 * i, w);
        }
        Ret::default()
    }

    /// A device whose vtable's `SetTransform` (slot 0xb0) is [`set_transform`]: (engine, device).
    fn test_device() -> (Engine, u32) {
        let mut e = Engine::new();
        SEEN.with(|s| s.set(e.mem.alloc(0x40)));
        e.register(0x0040_3000, set_transform);
        let vtable = e.mem.alloc(0x200);
        e.mem.set_u32(vtable + 0xb0, 0x0040_3000);
        let device = e.mem.alloc(0x10);
        e.mem.set_u32(device, vtable);
        (e, device)
    }

    /// The structures a call passes by address, by slot: which word and how many bytes.
    #[test]
    fn a_calls_structure_is_named_by_its_slot() {
        let args = [1, 0x5000, 3];
        for (slot, want) in [
            (0x178, Some((1, 48))),
            (0x180, Some((1, 48))),
            (0x1b4, Some((1, 48))),
            (0x1bc, Some((1, 48))),
            (0x188, Some((1, 12))),
            (0x1c4, Some((1, 12))),
            (0xb0, Some((1, 64))),
            (0xdc, Some((1, 16))),
            (0xbc, Some((0, 24))),
            (0xc4, Some((0, 68))),
            (0xcc, Some((1, 104))),
            (0xe4, None),
            (0x190, None),
            (0x184, None),
        ] {
            assert_eq!(device_structure(slot, &args), want, "slot {slot:#x}");
        }
    }

    /// A call with a structure on the stack for locals is noted with the structure's bytes; replayed, the
    /// structure comes from those bytes (the local holds other bytes by then) and the call counts as the draw's
    /// own ([`in_noted_call`]); the device's state reached outside a noted call is noted as unseen, inside one it
    /// is not, and not while the recorder is paused.
    #[test]
    fn the_recorder_notes_a_calls_structure_and_replays_it_from_its_bytes() {
        let (mut e, device) = test_device();
        let matrix: [u32; 16] = std::array::from_fn(|i| 100 + i as u32);
        device_record_begin();
        e.with_stack(0x40, |e, local| {
            for (i, w) in matrix.iter().enumerate() {
                e.mem.set_u32(local.addr() + 4 * i as u32, *w);
            }
            device_vcall(e, device, 0xb0, &[256, local.addr()]);
            for i in 0..16 {
                e.mem.set_u32(local.addr() + 4 * i, 0xdead);
            }
        });
        assert!(!device_record_unseen(), "inside the noted call");
        device_record_pause(true);
        note_device_state();
        device_record_pause(false);
        assert!(!device_record_unseen(), "paused");
        let calls = device_record_end();
        assert_eq!(calls.len(), 1);
        let call = &calls[0];
        assert_eq!(
            (call.this, call.slot, call.data_arg),
            (device, 0xb0, Some(1))
        );
        assert_eq!(call.data.len(), 64);
        let seen = SEEN.with(Cell::get);
        e.mem.set_u32(seen, 0);
        e.with_stack(0x40, |e, local| {
            for i in 0..16 {
                e.mem.set_u32(local.addr() + 4 * i, 0xbeef);
            }
            device_replay(e, call);
        });
        assert_eq!(
            std::array::from_fn::<u32, 16, _>(|i| e.mem.u32(seen + 4 * i as u32)),
            matrix,
            "the structure from the call's bytes"
        );
        assert!(!in_noted_call());
        device_record_begin();
        note_device_state();
        assert!(device_record_unseen(), "outside any noted call");
        device_record_end();
    }

    thread_local! {
        /// The calls the logging device got: (slot, a word: the state, or the first register's first word).
        static LOG: std::cell::RefCell<Vec<(u32, u32)>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    /// TEST DATA: a device's `SetRenderState(state, value)`: logs the state.
    fn render_state(_: &mut Engine, a: &[u32]) -> Ret {
        note_device_state();
        LOG.with(|l| l.borrow_mut().push((0xe4, a[1])));
        Ret::default()
    }

    /// TEST DATA: a device's `SetVertexShaderConstantF(start, data, count)`: logs the first register's first word.
    fn vertex_constants(e: &mut Engine, a: &[u32]) -> Ret {
        note_device_state();
        let word = e.mem.u32(a[2]);
        LOG.with(|l| l.borrow_mut().push((0x178, word)));
        Ret::default()
    }

    /// [`test_device`] with a logging `SetRenderState` (0xe4), `SetVertexShaderConstantF` (0x178) and `SetTransform`
    /// (0xb0, logged with word 0).
    fn logging_device() -> (Engine, u32) {
        let (mut e, device) = test_device();
        e.register(0x0040_3100, render_state);
        e.register(0x0040_3200, vertex_constants);
        e.register(0x0040_3300, |e, a| {
            LOG.with(|l| l.borrow_mut().push((0xb0, 0)));
            set_transform(e, a)
        });
        let vtable = e.mem.u32(device);
        e.mem.set_u32(vtable + 0xe4, 0x0040_3100);
        e.mem.set_u32(vtable + 0x178, 0x0040_3200);
        e.mem.set_u32(vtable + 0xb0, 0x0040_3300);
        LOG.with(|l| l.borrow_mut().clear());
        (e, device)
    }

    fn log() -> Vec<(u32, u32)> {
        LOG.with(|l| std::mem::take(&mut *l.borrow_mut()))
    }

    /// Deferred calls are not made: each answers at once and is kept in order, a constant upload with its registers
    /// as they were at the call; made later, they reach the device in their order with those registers. A call that
    /// cannot be deferred makes the kept ones first, then itself, and every call after it is made at once; a reach
    /// of the device's state outside the calls is noted.
    #[test]
    fn deferred_calls_are_kept_in_order_and_made_as_they_came() {
        let (mut e, device) = logging_device();
        let registers = e.mem.alloc(0x10);
        e.mem.set_u32(registers, 11);
        device_defer_begin();
        assert!(device_deferring());
        device_vcall(&mut e, device, 0xe4, &[7, 1]);
        device_set_vertex_constants(&mut e, device, 4, registers, 1);
        e.mem.set_u32(registers, 99);
        device_defer_mark();
        device_set_render_state(&mut e, device, 8, 0);
        assert!(log().is_empty(), "none made");
        assert_eq!(device_defer_end(), Deferral::Kept);
        with_deferred(|d| {
            let calls: Vec<_> = d
                .calls()
                .map(|(c, b)| (c.slot, c.args()[0], b.to_vec()))
                .collect();
            assert_eq!(
                calls,
                [
                    (0xe4, 7, vec![]),
                    (
                        0x178,
                        4,
                        [11u32, 0, 0, 0]
                            .iter()
                            .flat_map(|w| w.to_le_bytes())
                            .collect()
                    ),
                    (0xe4, 8, vec![]),
                ]
            );
            assert_eq!(d.mark(), 2);
        });
        device_deferred_make(&mut e);
        assert_eq!(
            log(),
            [(0xe4, 7), (0x178, 11), (0xe4, 8)],
            "in order, the registers of the call"
        );
        assert!(with_deferred(Deferred::is_empty));
        // A call that cannot be deferred.
        device_defer_begin();
        device_vcall(&mut e, device, 0xe4, &[9, 1]);
        e.with_stack(0x40, |e, local| {
            device_vcall(e, device, 0xb0, &[256, local.addr()]);
        });
        device_vcall(&mut e, device, 0xe4, &[10, 1]);
        assert_eq!(log(), [(0xe4, 9), (0xb0, 0), (0xe4, 10)]);
        assert_eq!(device_defer_end(), Deferral::Made);
        // A reach of the device's state outside the calls.
        device_defer_begin();
        note_device_state();
        assert_eq!(device_defer_end(), Deferral::Missed);
        assert_eq!(RECORDING.with(Cell::get), 0, "nothing watched after");
    }

    /// Inside a build's watched setter or camera call, a device call of the typed draw code reaching the device's
    /// state is fine; a reach outside such a call (the vtable from translated code) is noted; a hook's own pause
    /// inside the watched call is not watched; nothing outside the watch.
    #[test]
    fn a_watched_leaf_notes_a_reach_outside_the_typed_calls() {
        let (mut e, device) = logging_device();
        device_record_begin();
        device_record_pause(true);
        device_leaf_watch(true);
        device_vcall(&mut e, device, 0xe4, &[7, 1]);
        assert!(!device_leaf_unseen(), "the typed call's reach");
        device_record_pause(true);
        note_device_state();
        device_record_pause(false);
        assert!(!device_leaf_unseen(), "a hook's pause");
        note_device_state();
        assert!(device_leaf_unseen(), "outside the typed calls");
        device_leaf_watch(false);
        device_record_pause(false);
        assert!(!device_record_unseen(), "the leaf's calls are no record's");
        let calls = device_record_end();
        assert!(calls.is_empty(), "nothing noted inside the leaf");
        device_record_begin();
        assert!(!device_leaf_unseen(), "a new build starts clean");
        note_device_state();
        assert!(!device_leaf_unseen(), "not watched");
        device_record_end();
        assert_eq!(log(), [(0xe4, 7)]);
    }
}
