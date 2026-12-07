//! The runner: where the backend carries the commands out. [`Stream::direct`] on the calling
//! thread, at once; [`Stream::threaded`] on a render thread of its own, at most a frame behind.
//!
//! **Two producers** ([`Stream::cut`]). The game's main thread records its commands through the
//! stream; a drawing thread may record part of a frame (the world's draw) at the same time. Main
//! makes a cut where those commands belong and goes on; the drawing side records through the
//! [`Slot`] the cut gives, and closes it. The backend carries the commands out in the serial
//! order: main's up to the cut, then the slot's, then main's after the cut. The threaded runner
//! takes the slot's chunks as they come once it reaches the cut; the direct runner carries the
//! slot's commands out as they come (main's before the cut are done) and holds main's later ones
//! until the slot is closed; `NV_D3D9_RECORD` writes the same order. While a cut is open, main
//! never waits for the render thread past the cut's mark (no full-queue wait; a `Present` waits
//! only for the Presents before the mark) and makes no sync call: the layer above waits for the
//! slot first, outside its own lock, which the drawing side needs. The stream outlives its slots
//! in the game; dropped first, it leaves the slot's later commands undone (see [`Slot`]).

use crate::chunk::Chunk;
use crate::cmd::{Backend, Cmd, Data, Reply};
use crate::wire;
use std::collections::VecDeque;
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

/// How the threaded runner hands commands over.
#[derive(Debug, Clone)]
pub struct Settings {
    /// Presents the render thread may still have to carry out when `Present` returns: 1 (the
    /// default) lets the game start its next frame while the render thread finishes this one; 0
    /// returns only once this Present is carried out (`NV_RENDER_THREAD_FRAMES`).
    pub frames_in_flight: u64,
    /// A chunk is handed over at this many commands (`NV_RENDER_THREAD_CHUNK`) ...
    pub chunk_commands: usize,
    /// ... or this many bytes, at every Present and before every sync command.
    pub chunk_bytes: usize,
    /// Past this many bytes or chunks waiting, the recording thread waits for the render thread
    /// to carry out half of them (a loading burst of uploads stays bounded).
    pub max_queued_bytes: usize,
    pub max_queued_chunks: usize,
    /// `NV_D3D9_STREAM_CHECK=1`: the commands are hashed as recorded and as carried out, and a
    /// difference stops the run.
    pub check: bool,
    /// `NV_RENDER_THREAD_STATS=1`: a line a second on the hand-overs and the waits.
    pub stats: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            frames_in_flight: 1,
            chunk_commands: 1024,
            chunk_bytes: 256 << 10,
            max_queued_bytes: 64 << 20,
            max_queued_chunks: 64,
            check: false,
            stats: false,
        }
    }
}

impl Settings {
    /// The defaults, with the settings the environment gives.
    pub fn from_env() -> Settings {
        let number = |name: &str| std::env::var(name).ok()?.trim().parse::<u64>().ok();
        let mut s = Settings::default();
        if let Some(n) = number("NV_RENDER_THREAD_FRAMES") {
            s.frames_in_flight = n;
        }
        if let Some(n) = number("NV_RENDER_THREAD_CHUNK") {
            s.chunk_commands = (n as usize).max(1);
        }
        s.check = on("NV_D3D9_STREAM_CHECK");
        s.stats = on("NV_RENDER_THREAD_STATS");
        s
    }
}

fn on(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| v.trim() == "1")
}

/// The commands' way to a backend.
pub struct Stream {
    runner: Runner,
    presents: u32,
    record: Option<Arc<Mutex<Recording>>>,
    /// The cuts made so far; the open one, if its slot is not closed yet (or main has not seen
    /// it closed).
    cuts: u64,
    cut: Option<OpenCut>,
    /// The last cut whose slot the backend carried out, and when ([`Stream::last_cut_carried_out`]).
    cut_done: Arc<Mutex<Option<(u64, Instant)>>>,
    /// The direct runner's last Present carried out: its number and when ([`Stream::last_present_carried_out`]).
    presented: Option<(u32, Instant)>,
    /// [`Stream::submit_later`]'s reply when it was carried out at once (not by the threaded runner), until
    /// [`Stream::take_later`] takes it.
    later: Option<Reply>,
}

// One stream a run, made once and never moved on the way of a call: kept unboxed, so each
// command reaches the chunk without another pointer to follow.
#[allow(clippy::large_enum_variant)]
enum Runner {
    Direct(Box<dyn Backend>),
    /// The direct runner once a cut was made: the backend shared with the cut's [`Slot`].
    Shared(Arc<Mutex<Box<dyn Backend>>>),
    Threaded(Threaded),
}

/// `NV_D3D9_RECORD`: every command written as [`crate::wire`] encodes it.
struct Recording {
    out: Box<dyn Write + Send>,
    buf: Vec<u8>,
    /// [`Stream::record_repeatable`]: the window handles written as 0, the query reads left out.
    repeatable: bool,
    /// A write failed (printed once): nothing more is written.
    failed: bool,
}

impl Recording {
    /// Encodes `cmd` (its repeatable form where asked) at the end of `into`.
    fn encode(&self, cmd: Cmd<Data<'_>>, into: &mut Vec<u8>) {
        let written = if self.repeatable {
            repeatable_form(cmd)
        } else {
            Some(cmd)
        };
        if let Some(written) = &written {
            wire::encode(written, into);
        }
    }

    /// Writes `bytes`; a write that fails is printed and ends the recording.
    fn write(&mut self, bytes: &[u8]) {
        if self.failed || bytes.is_empty() {
            return;
        }
        if let Err(error) = self.out.write_all(bytes) {
            eprintln!(
                "NV_D3D9_RECORD: the command file could not be written ({error}); the recording stops"
            );
            self.failed = true;
        }
    }

    fn write_cmd(&mut self, cmd: Cmd<Data<'_>>) {
        let mut buf = std::mem::take(&mut self.buf);
        buf.clear();
        self.encode(cmd, &mut buf);
        self.write(&buf);
        self.buf = buf;
    }
}

/// A cut main has made and not yet seen closed ([`Stream::cut`]).
struct OpenCut {
    id: u64,
    /// The last cut whose slot was closed (shared with the slot).
    closed: Arc<AtomicU64>,
    /// Main's commands after the cut, held for the direct runner until the slot is closed.
    held: Chunk,
    /// ... and their encoding for the recording.
    held_record: Vec<u8>,
}

impl std::fmt::Debug for Stream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Stream")
            .field("threaded", &self.is_threaded())
            .field("presents", &self.presents)
            .field("recording", &self.record.is_some())
            .field("cut", &self.cut.as_ref().map(|c| c.id))
            .finish()
    }
}

fn lock_any<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Stream {
    fn with(runner: Runner) -> Stream {
        Stream {
            runner,
            presents: 0,
            record: None,
            cuts: 0,
            cut: None,
            cut_done: Arc::new(Mutex::new(None)),
            presented: None,
            later: None,
        }
    }

    /// Commands carried out on the calling thread as they come: the calls the backend makes are
    /// the ones a direct call would make, in the same place.
    pub fn direct(backend: Box<dyn Backend>) -> Stream {
        Stream::with(Runner::Direct(backend))
    }

    /// Commands carried out on a render thread (named `nv-render`), which owns `backend`.
    pub fn threaded(backend: Box<dyn Backend>, settings: Settings) -> Stream {
        Stream::with(Runner::Threaded(Threaded::start(backend, settings)))
    }

    pub fn is_threaded(&self) -> bool {
        matches!(self.runner, Runner::Threaded(_))
    }

    /// The presents submitted so far (the last [`Cmd::Present`]'s `frame`).
    pub fn presents(&self) -> u32 {
        self.presents
    }

    /// From now on every command is also written to `out` ([`crate::wire`]'s file: [`wire::MAGIC`]
    /// first). A write that fails is printed and ends the recording.
    pub fn record_to(&mut self, mut out: Box<dyn Write + Send>) -> std::io::Result<()> {
        out.write_all(&wire::header())?;
        self.record = Some(Arc::new(Mutex::new(Recording {
            out,
            buf: Vec::new(),
            repeatable: false,
            failed: false,
        })));
        Ok(())
    }

    /// [`Stream::record_to`] for `NV_REPEATABLE` (a test mode): what differs between two runs of
    /// the same exe with the same input is left out, so their files compare byte for byte: the
    /// real windows' handles ([`Cmd::CreateDevice`], [`Cmd::Reset`], [`Cmd::Present`]) are
    /// written as 0, and [`Cmd::QueryGetData`] (a read, which draws nothing, made as often as the
    /// GPU takes) is not written.
    pub fn record_repeatable(&mut self, out: Box<dyn Write + Send>) -> std::io::Result<()> {
        self.record_to(out)?;
        if let Some(r) = &self.record {
            lock_any(r).repeatable = true;
        }
        Ok(())
    }

    /// Writes out what is recorded so far (`NV_REPEATABLE`'s end, before the process ends). Main's
    /// commands held for a slot that is closed now are written first; while the slot is still
    /// open they are left out (a line says so), so the layer closes the last slot before this.
    pub fn finish_recording(&mut self) {
        if self.holding() && self.record.is_some() {
            eprintln!(
                "NV_D3D9_RECORD: the drawing side's slot is still open at the recording's end: \
                 main's commands after its cut are left out"
            );
        }
        if let Some(r) = &self.record {
            if let Err(error) = lock_any(r).out.flush() {
                eprintln!("NV_D3D9_RECORD: the command file could not be written ({error})");
            }
        }
    }

    /// Carries out `cmd` or queues it. A sync command ([`Cmd::is_sync`]) returns its reply once
    /// every command before it is carried out; a [`Cmd::Present`] gets its `frame` number here and
    /// returns once no more than [`Settings::frames_in_flight`] presents are left to carry out
    /// (while a cut is open, at most the Presents before its mark are waited for); any other
    /// returns [`Reply::None`] at once.
    ///
    /// # Panics
    /// On a sync command while a cut's slot is open: its reply would come after the slot's
    /// commands, which the drawing side may be waiting to record (see the module's notes).
    #[inline]
    pub fn submit(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
        #[cfg(debug_assertions)]
        if let Err(why) = cmd.check() {
            panic!("a malformed command: {why}");
        }
        // Every call but a cut's, a recording's or a Present: straight to the runner, the command passed on as
        // it came and the reply returned as the backend gives it (no copy of either on the way). This part is
        // inlined into the caller; everything else is in `submit_rest`, out of line, so the common call pays
        // for none of its registers or stack.
        if self.cut.is_none() && self.record.is_none() && !matches!(cmd, Cmd::Present { .. }) {
            match &mut self.runner {
                Runner::Direct(backend) => return backend.execute(cmd),
                Runner::Threaded(t) if !cmd.is_sync() => {
                    t.record(cmd);
                    return Reply::None;
                }
                _ => {}
            }
        }
        self.submit_rest(cmd)
    }

    /// [`Stream::submit`] for everything but the common call: a cut, a recording, a Present, a sync call on
    /// the threaded runner, or the shared runner.
    #[inline(never)]
    fn submit_rest(&mut self, mut cmd: Cmd<Data<'_>>) -> Reply {
        if self.cut.is_none() && self.record.is_none() && !matches!(cmd, Cmd::Present { .. }) {
            return match &mut self.runner {
                Runner::Direct(backend) => backend.execute(cmd),
                Runner::Threaded(t) => t.submit(cmd, false),
                Runner::Shared(backend) => lock_any(backend).execute(cmd),
            };
        }
        if let Cmd::Present { frame, .. } = &mut cmd {
            self.presents = self.presents.wrapping_add(1);
            *frame = self.presents;
        }
        let holding = self.holding();
        if holding && cmd.is_sync() {
            panic!(
                "main's sync call ({}) while the drawing side's slot is open: its reply would come \
                 after the slot, so the caller waits for the slot first (Stream::cut_waiter)",
                cmd.name()
            );
        }
        if let Some(r) = &self.record {
            let mut r = lock_any(r);
            match &mut self.cut {
                Some(open) => r.encode(cmd, &mut open.held_record),
                None => r.write_cmd(cmd),
            }
        }
        let frame = match cmd {
            Cmd::Present { frame, .. } => Some(frame),
            _ => None,
        };
        let reply = match &mut self.runner {
            Runner::Direct(backend) => backend.execute(cmd),
            Runner::Shared(backend) => match &mut self.cut {
                Some(open) => {
                    open.held.push(cmd);
                    return Reply::None;
                }
                None => lock_any(backend).execute(cmd),
            },
            Runner::Threaded(t) => return t.submit(cmd, holding),
        };
        if let Some(frame) = frame {
            self.presented = Some((frame, Instant::now()));
        }
        reply
    }

    /// A sync command whose caller takes its reply later ([`Stream::take_later`]), not waiting for it
    /// now: the threaded runner hands it over and goes on (the reply waits on the queue; a sync command
    /// submitted meanwhile first takes it aside, so each reply goes to its own caller). Carried out
    /// at once, its reply kept, by the direct runner and while the commands are recorded. A cut whose
    /// slot is closed is settled first; with its slot still open the command is a sync call made
    /// while holding (the caller closes the slot first, as for any sync call). One at a time: the
    /// reply is taken before the next.
    ///
    /// # Panics
    /// On a command that is not sync, or while an earlier one's reply has not been taken.
    pub fn submit_later(&mut self, cmd: Cmd<Data<'_>>) {
        assert!(cmd.is_sync(), "a reply taken later is a sync command's");
        assert!(
            !self.later_waiting(),
            "a reply taken later before the next is asked for"
        );
        // A closed cut settled first (`holding`), so the threaded runner still hands the command over.
        if !self.holding() && self.cut.is_none() && self.record.is_none() {
            if let Runner::Threaded(t) = &mut self.runner {
                t.submit_later(cmd);
                return;
            }
        }
        self.later = Some(self.submit(cmd));
    }

    /// [`Stream::submit_later`]'s reply, once every command before it is carried out (waiting for it
    /// on the threaded runner if it is not in yet); `None` when none is waiting.
    pub fn take_later(&mut self) -> Option<Reply> {
        if let Some(reply) = self.later.take() {
            return Some(reply);
        }
        match &mut self.runner {
            Runner::Threaded(t) => t.take_later(),
            Runner::Direct(_) | Runner::Shared(_) => None,
        }
    }

    /// Whether a reply of [`Stream::submit_later`] is still to be taken.
    pub fn later_waiting(&self) -> bool {
        self.later.is_some()
            || matches!(&self.runner, Runner::Threaded(t) if t.later || t.later_reply.is_some())
    }

    /// A cut of main's stream: what the drawing side records through the returned [`Slot`] is
    /// carried out after every command main submitted before this call and before every command
    /// main submits after it. One cut at a time: the slot must be closed (and main must have
    /// submitted a command since, or called [`Stream::settle`]) before the next.
    ///
    /// # Panics
    /// While another cut is open.
    pub fn cut(&mut self) -> Slot {
        assert!(!self.holding(), "a cut is open: one drawing slot at a time");
        self.cuts += 1;
        let id = self.cuts;
        let closed = Arc::new(AtomicU64::new(0));
        if let Runner::Direct(_) = self.runner {
            // Shared with the slot until it is closed and settled ([`Stream::settle_cut`]).
            let Runner::Direct(backend) =
                std::mem::replace(&mut self.runner, Runner::Direct(Box::new(Nothing)))
            else {
                unreachable!()
            };
            self.runner = Runner::Shared(Arc::new(Mutex::new(backend)));
        }
        let side = match &mut self.runner {
            Runner::Direct(_) => unreachable!("made shared above"),
            Runner::Shared(backend) => SlotSide::Direct(Some(Arc::clone(backend))),
            Runner::Threaded(t) => SlotSide::Threaded(t.cut(id)),
        };
        self.cut = Some(OpenCut {
            id,
            closed: Arc::clone(&closed),
            held: Chunk::default(),
            held_record: Vec::new(),
        });
        Slot {
            cut: id,
            side,
            record: self.record.clone(),
            closed,
            cut_done: Arc::clone(&self.cut_done),
            done: false,
        }
    }

    /// Whether a cut is open: its slot not closed yet (a slot closed since is settled here).
    pub fn cut_open(&mut self) -> bool {
        self.holding()
    }

    /// What waits for the open cut's slot to be closed, without the stream: the layer above
    /// holds it while its own lock is released ([`CutWaiter::wait`]). `None` without an open cut.
    pub fn cut_waiter(&mut self) -> Option<CutWaiter> {
        if !self.holding() {
            return None;
        }
        self.cut.as_ref().map(|open| CutWaiter {
            id: open.id,
            closed: Arc::clone(&open.closed),
        })
    }

    /// Main's commands held back for a slot that is closed now are carried out (direct runner)
    /// and written (recording): what [`Stream::submit`] does first anyway.
    pub fn settle(&mut self) {
        self.holding();
    }

    /// The last Present the backend has carried out: its number ([`Cmd::Present`]'s `frame`) and when
    /// (the render thread's clock on the threaded runner, at the end of the chunk it ended; the
    /// call's return on the direct one). The delay log (`NV_FRAME_LOG`) pairs it with the frame's
    /// poll of the controls.
    pub fn last_present_carried_out(&self) -> Option<(u32, Instant)> {
        match &self.runner {
            Runner::Threaded(t) => lock(&t.shared.queue)
                .present_done
                .map(|(n, at)| (n as u32, at)),
            _ => self.presented,
        }
    }

    /// The last cut whose slot the backend has carried out, and when (the render thread's clock
    /// on the threaded runner; the slot's close on the direct one).
    pub fn last_cut_carried_out(&self) -> Option<(u64, Instant)> {
        match &self.runner {
            Runner::Threaded(t) => lock(&t.shared.queue).cut_done,
            _ => *lock_any(&self.cut_done),
        }
    }

    /// Whether a cut is open: its slot not closed yet. A slot closed since is settled first
    /// ([`Stream::settle_cut`]). Without a cut (every call but the world draw's), one test.
    #[inline(always)]
    fn holding(&mut self) -> bool {
        self.cut.is_some() && self.cut_still_open()
    }

    /// [`Stream::holding`] with a cut: false, and the cut settled, once its slot is closed.
    #[cold]
    #[inline(never)]
    fn cut_still_open(&mut self) -> bool {
        match &self.cut {
            Some(open) if open.closed.load(Ordering::Acquire) < open.id => true,
            Some(_) => {
                self.settle_cut();
                false
            }
            None => false,
        }
    }

    /// The open cut's slot is closed: main's held commands go on (written to the recording,
    /// carried out on the direct runner, whose backend is main's alone again).
    fn settle_cut(&mut self) {
        let open = self.cut.take().expect("a closed cut to settle");
        if let Some(r) = &self.record {
            lock_any(r).write(&open.held_record);
        }
        if let Runner::Shared(backend) = &self.runner {
            let mut backend = lock_any(backend);
            for i in 0..open.held.len() {
                let cmd = open.held.get(i);
                backend.execute(cmd);
                if let Cmd::Present { frame, .. } = cmd {
                    self.presented = Some((frame, Instant::now()));
                }
            }
        }
        if let Runner::Shared(_) = self.runner {
            let Runner::Shared(shared) =
                std::mem::replace(&mut self.runner, Runner::Direct(Box::new(Nothing)))
            else {
                unreachable!()
            };
            // The slot let go of it before it was marked closed ([`Slot::end`]).
            self.runner = match Arc::try_unwrap(shared) {
                Ok(backend) => {
                    Runner::Direct(backend.into_inner().unwrap_or_else(PoisonError::into_inner))
                }
                Err(shared) => Runner::Shared(shared),
            };
        }
    }

    /// Counts an event of the layer above for `NV_RENDER_THREAD_STATS` (an answer it gave without
    /// waiting for the render thread, say): printed a frame, by name. Nothing on the calling thread
    /// or without the stats.
    pub fn note(&mut self, what: &'static str) {
        if let Runner::Threaded(t) = &mut self.runner {
            t.stats.note(what);
        }
    }

    /// Hands what is recorded to the render thread now, without waiting.
    pub fn flush(&mut self) {
        let holding = self.holding();
        if let Runner::Threaded(t) = &mut self.runner {
            t.hand_over(holding);
        }
    }

    /// The bytes and chunks handed over and not yet carried out (tests).
    #[cfg(test)]
    pub(crate) fn queued(&self) -> (usize, usize) {
        match &self.runner {
            Runner::Direct(_) | Runner::Shared(_) => (0, 0),
            Runner::Threaded(t) => {
                let q = lock(&t.shared.queue);
                (q.queued_bytes, q.chunks.len())
            }
        }
    }

    /// The cuts' slots on the render thread's queue, not yet carried out: the chunks waiting in
    /// each, oldest first (tests).
    #[cfg(test)]
    pub(crate) fn queued_slots(&self) -> Vec<usize> {
        match &self.runner {
            Runner::Threaded(t) => lock(&t.shared.queue)
                .slots
                .iter()
                .map(|s| s.chunks.len())
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Whether the direct runner's backend is shared with a slot (tests).
    #[cfg(test)]
    pub(crate) fn backend_shared(&self) -> bool {
        matches!(self.runner, Runner::Shared(_))
    }

    /// The render thread panics in its own bookkeeping at the next cut's mark (tests).
    #[cfg(test)]
    pub(crate) fn fail_at_next_mark(&self) {
        if let Runner::Threaded(t) = &self.runner {
            lock(&t.shared.queue).fail_at_mark = true;
        }
    }

    /// [`stop_render_at_exit`] for this stream alone, callable from any thread (tests run many
    /// streams at once).
    #[cfg(test)]
    pub(crate) fn stopper(&self) -> impl Fn(Duration) -> RenderStop + Send + 'static {
        let shared = match &self.runner {
            Runner::Threaded(t) => Some(Arc::clone(&t.shared)),
            _ => None,
        };
        move |limit| {
            shared.as_ref().map_or(RenderStop::NothingToStop, |s| {
                stop_all(std::slice::from_ref(s), Instant::now() + limit)
            })
        }
    }

    /// How many of [`LIVE`]'s entries are this stream's shared side: one for a threaded stream,
    /// which the stop at the process's end ([`stop_render_at_exit`]) then finds (tests).
    #[cfg(test)]
    pub(crate) fn live_entries(&self) -> usize {
        let Runner::Threaded(t) = &self.runner else {
            return 0;
        };
        LIVE.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .filter_map(Weak::upgrade)
            .filter(|shared| Arc::ptr_eq(shared, &t.shared))
            .count()
    }

    /// Returns once every command submitted is carried out (after an open cut's slot is closed).
    pub fn finish(&mut self) {
        if let Some(waiter) = self.cut_waiter() {
            waiter.wait();
            self.holding();
        }
        if let Runner::Threaded(t) = &mut self.runner {
            t.hand_over(false);
            drop(t.wait(|q| q.done == q.handed));
        }
    }
}

/// Stands in for the backend while it moves into its shared place ([`Stream::cut`]).
struct Nothing;

impl Backend for Nothing {
    fn execute(&mut self, _: Cmd<Data<'_>>) -> Reply {
        Reply::None
    }
}

/// Waits for a cut's slot to be closed ([`Stream::cut_waiter`]).
#[derive(Clone)]
pub struct CutWaiter {
    id: u64,
    closed: Arc<AtomicU64>,
}

impl CutWaiter {
    /// Whether the slot is closed.
    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::Acquire) >= self.id
    }

    /// Returns once the slot is closed (a short sleep between looks: the drawing side's whole draw
    /// is waited for, a millisecond's lag does not matter).
    pub fn wait(&self) {
        while !self.is_closed() {
            std::thread::sleep(Duration::from_micros(200));
        }
    }
}

/// The drawing side's place in main's stream ([`Stream::cut`]): its commands are carried out
/// after main's before the cut and before main's after it. [`Slot::close`] (or dropping it) ends it.
///
/// The stream outlives its slots in the game (the drawing job is joined first). Dropped while a
/// slot is open, the stream goes without the rest of it: on the threaded runner the slot's later
/// commands are dropped and its sync calls answer [`Reply::None`] (a reply already given is still
/// taken); on the direct runner the slot keeps the backend and carries them out, and main's held
/// commands are dropped.
pub struct Slot {
    cut: u64,
    side: SlotSide,
    record: Option<Arc<Mutex<Recording>>>,
    closed: Arc<AtomicU64>,
    cut_done: Arc<Mutex<Option<(u64, Instant)>>>,
    done: bool,
}

// One slot a cut, made once and kept where it was made: unboxed, as [`Runner`].
#[allow(clippy::large_enum_variant)]
enum SlotSide {
    /// The direct runner's backend: the slot's commands are carried out as they come. Let go of
    /// at the close, so main has it alone again.
    Direct(Option<Arc<Mutex<Box<dyn Backend>>>>),
    Threaded(SlotThreaded),
}

impl std::fmt::Debug for Slot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Slot").field("cut", &self.cut).finish()
    }
}

impl Slot {
    /// The cut's number (1, 2, ... in the run).
    pub fn cut(&self) -> u64 {
        self.cut
    }

    /// Carries out `cmd` in the slot or queues it, as [`Stream::submit`] does for main. A sync
    /// command's reply comes after every command before it in the serial order.
    ///
    /// # Panics
    /// On a [`Cmd::Present`]: the drawing side does not present.
    pub fn submit(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
        #[cfg(debug_assertions)]
        if let Err(why) = cmd.check() {
            panic!("a malformed command: {why}");
        }
        assert!(
            !matches!(cmd, Cmd::Present { .. }),
            "a Present from the drawing side"
        );
        assert!(!self.done, "a command after the slot was closed");
        if let Some(r) = &self.record {
            lock_any(r).write_cmd(cmd);
        }
        match &mut self.side {
            SlotSide::Direct(backend) => {
                lock_any(backend.as_ref().expect("an open slot holds the backend")).execute(cmd)
            }
            SlotSide::Threaded(t) => t.submit(cmd),
        }
    }

    /// The slot is complete: main's commands after the cut follow.
    pub fn close(mut self) {
        self.end();
    }

    fn end(&mut self) {
        if self.done {
            return;
        }
        self.done = true;
        match &mut self.side {
            SlotSide::Direct(backend) => {
                // Let go of before the slot is seen closed: main takes the backend back whole.
                *backend = None;
                *lock_any(&self.cut_done) = Some((self.cut, Instant::now()));
            }
            SlotSide::Threaded(t) => t.close(),
        }
        self.closed.store(self.cut, Ordering::Release);
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        self.end();
    }
}

/// What [`Stream::record_repeatable`] writes for `cmd`: the window handles as 0, a query read not
/// at all.
pub(crate) fn repeatable_form(cmd: Cmd<Data<'_>>) -> Option<Cmd<Data<'_>>> {
    Some(match cmd {
        Cmd::CreateDevice {
            device,
            behavior,
            present,
            back_buffers,
            depth_stencil,
            ..
        } => Cmd::CreateDevice {
            device,
            focus: 0,
            window: 0,
            behavior,
            present,
            back_buffers,
            depth_stencil,
        },
        Cmd::Reset {
            device,
            present,
            back_buffers,
            depth_stencil,
            ..
        } => Cmd::Reset {
            device,
            window: 0,
            present,
            back_buffers,
            depth_stencil,
        },
        Cmd::Present {
            device,
            source,
            dest,
            dirty,
            model,
            frame,
            ..
        } => Cmd::Present {
            device,
            source,
            dest,
            window: 0,
            dirty,
            model,
            frame,
        },
        Cmd::QueryGetData { .. } => return None,
        other => other,
    })
}

impl Drop for Stream {
    fn drop(&mut self) {
        // A slot closed meanwhile: main's held commands are carried out and written first.
        self.holding();
        if let Some(r) = &self.record {
            let _ = lock_any(r).out.flush();
        }
    }
}

/// The recording side of the threaded runner.
struct Threaded {
    shared: Arc<Shared>,
    chunk: Chunk,
    settings: Settings,
    presents: u64,
    /// The Presents main submitted before the last cut's mark: while the cut is open, the most a
    /// Present waits for.
    cut_presents: u64,
    /// `check`: the hash of every command main recorded.
    hash: u64,
    encoded: Vec<u8>,
    stats: Stats,
    /// [`Stream::submit_later`]: a sync command handed over whose reply is still on the queue (`Queue::reply`).
    later: bool,
    /// Its reply, taken off the queue before a later sync command's ([`Threaded::submit`]).
    later_reply: Option<Reply>,
    /// Its command's name (the reply wait's stats).
    later_name: &'static str,
}

/// The threaded streams' shared sides, for [`stop_render_at_exit`] (a run has one).
static LIVE: Mutex<Vec<Weak<Shared>>> = Mutex::new(Vec::new());

/// What [`stop_render_at_exit`] found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderStop {
    /// No render thread was running, it had already been stopped or dropped with its stream, or
    /// the caller is the render thread itself.
    NothingToStop,
    /// The render thread finished the chunk it was carrying out and was joined.
    Stopped,
    /// The thread had not ended when the limit passed.
    StillRunning,
}

/// At the end of the process: every render thread stops at the end of the chunk it is carrying
/// out, the chunks still queued left undone, and the stop waits until it has ended, at most
/// `limit` in all (every stream is signalled before the first wait). The thread ends whoever
/// holds its handle (a stream being dropped joins it too). The recording sides do not fail: a
/// producer's submission or a waiting query parks for good (the process is ending, and a panic
/// would be taken for a game stop), and no waiter waits for a reply that will not come. Ending
/// the process under a Present still inside the graphics driver ran the driver's exit teardown
/// under it (a segfault and a core dump, 2026-12-06).
pub fn stop_render_at_exit(limit: Duration) -> RenderStop {
    let deadline = Instant::now() + limit;
    // The list's lock is let go before the stop's waits.
    let streams: Vec<_> = match lock_until(&LIVE, deadline) {
        Some(live) => live.iter().filter_map(Weak::upgrade).collect(),
        None => return RenderStop::StillRunning,
    };
    stop_all(&streams, deadline)
}

/// [`stop_render_at_exit`] for `streams`, until `deadline`.
fn stop_all(streams: &[Arc<Shared>], deadline: Instant) -> RenderStop {
    let mut result = RenderStop::NothingToStop;
    let mut waiting = Vec::new();
    for shared in streams {
        match shared.signal_stop(deadline) {
            Ok(true) => waiting.push(shared),
            Ok(false) => {}
            Err(()) => result = RenderStop::StillRunning,
        }
    }
    for shared in waiting {
        if !shared.wait_ended(deadline) {
            result = RenderStop::StillRunning;
        } else if result == RenderStop::NothingToStop {
            result = RenderStop::Stopped;
        }
    }
    result
}

/// `m`'s lock, tried until `deadline` (None when a holder keeps it past that).
fn lock_until<T>(m: &Mutex<T>, deadline: Instant) -> Option<MutexGuard<'_, T>> {
    loop {
        match m.try_lock() {
            Ok(q) => return Some(q),
            Err(std::sync::TryLockError::Poisoned(p)) => return Some(p.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) => {
                if Instant::now() >= deadline {
                    return None;
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }
}

/// What both sides share.
struct Shared {
    /// The render thread stopped (`Queue::dead` says why): read at every command, so the
    /// recording side stops at its next call.
    dead: AtomicBool,
    /// [`stop_render_at_exit`] signalled this stream: its recording sides park at their next call
    /// ([`stopped`]).
    ending: AtomicBool,
    queue: Mutex<Queue>,
    /// The render thread's handle, until it is joined (by the stream's drop or [`Shared::stop`]).
    thread: Mutex<Option<std::thread::JoinHandle<()>>>,
    /// The render thread's last act: it has ended ([`Shared::wait_ended`]), whoever joins it.
    ended: Mutex<bool>,
    ended_cv: Condvar,
    /// The render thread's id, to tell a stop called from it.
    render_id: std::sync::OnceLock<std::thread::ThreadId>,
    /// The render thread waits on it for chunks.
    work: Condvar,
    /// The recording threads wait on it for the render thread's progress.
    progress: Condvar,
}

impl Shared {
    /// Tells the render thread to end after its chunk: true when it is to be waited for
    /// ([`Shared::wait_ended`]), false when there is nothing to wait for (it has ended, or the
    /// caller is the render thread); the error is the queue's lock not free by `deadline`.
    fn signal_stop(&self, deadline: Instant) -> Result<bool, ()> {
        if self.render_id.get() == Some(&std::thread::current().id())
            || *self.ended.lock().unwrap_or_else(PoisonError::into_inner)
        {
            return Ok(false);
        }
        self.ending.store(true, Ordering::SeqCst);
        self.dead.store(true, Ordering::SeqCst);
        let mut q = lock_until(&self.queue, deadline).ok_or(())?;
        q.chunks.clear();
        for slot in &mut q.slots {
            slot.chunks.clear();
        }
        q.closing = true;
        drop(q);
        self.work.notify_all();
        self.progress.notify_all();
        Ok(true)
    }

    /// True once the render thread has ended (and its handle, if this holds it, is joined) by
    /// `deadline`.
    fn wait_ended(&self, deadline: Instant) -> bool {
        let ended = self.ended.lock().unwrap_or_else(PoisonError::into_inner);
        let (ended, _) = self
            .ended_cv
            .wait_timeout_while(
                ended,
                deadline.saturating_duration_since(Instant::now()),
                |ended| !*ended,
            )
            .unwrap_or_else(PoisonError::into_inner);
        if !*ended {
            return false;
        }
        drop(ended);
        let Some(mut slot) = lock_until(&self.thread, deadline) else {
            return false;
        };
        if let Some(thread) = slot.as_ref() {
            while !thread.is_finished() {
                if Instant::now() >= deadline {
                    return false;
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        if let Some(thread) = slot.take() {
            let _ = thread.join();
        }
        true
    }
}

#[derive(Default)]
struct Queue {
    chunks: VecDeque<Chunk>,
    /// Emptied chunks to reuse.
    free: Vec<Chunk>,
    queued_bytes: usize,
    /// Chunks handed over, and carried out.
    handed: u64,
    done: u64,
    presents_done: u64,
    /// The last sync command's reply, until taken.
    reply: Option<Reply>,
    /// The cuts' slots not yet carried out, oldest first ([`Stream::cut`]): a slot closed but not
    /// yet reached may wait behind the next cut's.
    slots: VecDeque<SlotQueue>,
    /// The last cut whose slot was carried out, and when.
    cut_done: Option<(u64, Instant)>,
    /// The last Present carried out (its number, `presents_done` then) and when.
    present_done: Option<(u64, Instant)>,
    /// The render thread's time carrying commands out.
    busy: Duration,
    closing: bool,
    /// Why the render thread stopped (its backend panicked).
    dead: Option<String>,
    renderer_sleeps: bool,
    /// Recording threads waiting for progress (main, the drawing side).
    waiters: u32,
    /// [`Stream::fail_at_next_mark`].
    #[cfg(test)]
    fail_at_mark: bool,
}

/// One cut's slot on the queue: its chunks as the drawing side hands them over, their bytes,
/// whether it is closed, and the reply to its last sync command.
#[derive(Default)]
struct SlotQueue {
    cut: u64,
    chunks: VecDeque<Chunk>,
    bytes: usize,
    closed: bool,
    reply: Option<Reply>,
    /// The stream closed before the slot did: the render thread went on without the rest of it
    /// (see [`Slot`]).
    gone: bool,
}

impl Queue {
    /// Cut `cut`'s slot (it is on the queue from the cut until it is carried out).
    fn slot(&mut self, cut: u64) -> &mut SlotQueue {
        self.slots
            .iter_mut()
            .find(|s| s.cut == cut)
            .expect("a slot is on the queue until it is carried out")
    }

    /// Cut `cut`'s slot while the render thread still takes its commands.
    fn open_slot(&mut self, cut: u64) -> Option<&mut SlotQueue> {
        self.slots.iter_mut().find(|s| s.cut == cut && !s.gone)
    }
}

/// Emptied chunks kept for reuse.
const FREE_CHUNKS: usize = 4;

/// How long the render thread sleeps between turns of a backend's idle work while it has more
/// ([`Backend::idle`]): a GPU answer is seen this soon after it comes in.
pub const IDLE_POLL: Duration = Duration::from_millis(1);

fn lock(m: &Mutex<Queue>) -> MutexGuard<'_, Queue> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The queue, once `ready` holds for it (panics when the render thread stopped).
fn wait_for(shared: &Shared, mut ready: impl FnMut(&Queue) -> bool) -> MutexGuard<'_, Queue> {
    let mut q = lock(&shared.queue);
    loop {
        q = stopped(shared, q);
        if ready(&q) {
            return q;
        }
        q.waiters += 1;
        q = shared
            .progress
            .wait(q)
            .unwrap_or_else(PoisonError::into_inner);
        q.waiters -= 1;
    }
}

impl Threaded {
    fn start(backend: Box<dyn Backend>, settings: Settings) -> Threaded {
        let shared = Arc::new(Shared {
            dead: AtomicBool::new(false),
            ending: AtomicBool::new(false),
            queue: Mutex::new(Queue::default()),
            thread: Mutex::new(None),
            ended: Mutex::new(false),
            ended_cv: Condvar::new(),
            render_id: std::sync::OnceLock::new(),
            work: Condvar::new(),
            progress: Condvar::new(),
        });
        let theirs = Arc::clone(&shared);
        let check = settings.check;
        let thread = std::thread::Builder::new()
            .name("nv-render".into())
            .spawn(move || {
                let _ = theirs.render_id.set(std::thread::current().id());
                qos::thread_started();
                // Its blocking calls into the graphics API are timed for the hitch log ([`crate::hitch`]).
                crate::hitch::set_side(crate::hitch::Side::Render);
                // The backend's panics are caught where it is called; one of the render thread's
                // own (its slot bookkeeping) stops both recording sides with its reason too, so
                // neither waits for it forever.
                let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    render(&theirs, backend, check)
                }));
                if let Err(panic) = ran {
                    let q = lock(&theirs.queue);
                    if q.dead.is_none() {
                        die(&theirs, q, &*panic);
                    }
                }
                *theirs.ended.lock().unwrap_or_else(PoisonError::into_inner) = true;
                theirs.ended_cv.notify_all();
            })
            .expect("the render thread starts");
        *shared.thread.lock().unwrap_or_else(PoisonError::into_inner) = Some(thread);
        {
            let mut live = LIVE.lock().unwrap_or_else(PoisonError::into_inner);
            live.retain(|w| w.strong_count() > 0);
            live.push(Arc::downgrade(&shared));
        }
        Threaded {
            shared,
            chunk: Chunk::default(),
            stats: Stats {
                on: settings.stats,
                ..Stats::default()
            },
            settings,
            presents: 0,
            cut_presents: 0,
            hash: wire::HASH_START,
            encoded: Vec::new(),
            later: false,
            later_reply: None,
            later_name: "",
        }
    }

    /// [`Threaded::submit`] for the common command (no cut open, not a sync call, not a Present): only
    /// what it needs, inlined into [`Stream::submit`]'s fast path, with no copy of the command on the
    /// way to [`Chunk::push`] and no name looked up (the name is only read for a sync call's stats).
    #[inline(always)]
    fn record(&mut self, cmd: Cmd<Data<'_>>) {
        if self.shared.dead.load(Ordering::Relaxed) {
            drop(stopped(&self.shared, lock(&self.shared.queue)));
        }
        if self.settings.check {
            self.check_hash(&cmd);
        }
        self.stats.commands += 1;
        self.chunk.push(cmd);
        if self.chunk.len() >= self.settings.chunk_commands
            || self.chunk.bytes >= self.settings.chunk_bytes
        {
            self.hand_over(false);
        }
    }

    #[cold]
    #[inline(never)]
    fn check_hash(&mut self, cmd: &Cmd<Data<'_>>) {
        self.encoded.clear();
        wire::encode(cmd, &mut self.encoded);
        self.hash = wire::hash(self.hash, &self.encoded);
    }

    /// `holding`: a cut is open (no full-queue wait, no Present after the mark waited for).
    fn submit(&mut self, cmd: Cmd<Data<'_>>, holding: bool) -> Reply {
        if self.shared.dead.load(Ordering::Relaxed) {
            drop(stopped(&self.shared, lock(&self.shared.queue)));
        }
        if self.settings.check {
            self.encoded.clear();
            wire::encode(&cmd, &mut self.encoded);
            self.hash = wire::hash(self.hash, &self.encoded);
        }
        self.stats.commands += 1;
        let sync = cmd.is_sync();
        let present = matches!(cmd, Cmd::Present { .. });
        let name = cmd.name();
        if sync && self.later {
            // The queue keeps one reply: a reply taken later goes aside before this one is asked for.
            self.later_reply = self.take_later();
        }
        self.chunk.push(cmd);
        if sync {
            self.chunk.reply_wanted = true;
            self.hand_over(holding);
            self.reply(name)
        } else if present {
            self.presents += 1;
            self.hand_over(holding);
            let mut need = self.presents.saturating_sub(self.settings.frames_in_flight);
            if holding {
                // The render thread may be waiting at the cut's mark for the drawing side, which
                // may be waiting for main: only the Presents before the mark are waited for.
                need = need.min(self.cut_presents);
            }
            crate::hitch::note_wait(2);
            let t = Instant::now();
            drop(self.wait(|q| q.presents_done >= need));
            crate::hitch::note_wait(0);
            let d = t.elapsed();
            self.stats.present.add(d);
            crate::hitch::add_time(crate::hitch::Count::PresentWaitNs, d);
            self.stats.frame(&self.shared);
            Reply::None
        } else {
            if self.chunk.len() >= self.settings.chunk_commands
                || self.chunk.bytes >= self.settings.chunk_bytes
            {
                self.hand_over(holding);
            }
            Reply::None
        }
    }

    /// The reply of the sync command handed over last, once it is in (counted as a reply wait).
    fn reply(&mut self, name: &'static str) -> Reply {
        crate::hitch::note_wait(1);
        let t = Instant::now();
        let reply = self
            .wait(|q| q.reply.is_some())
            .reply
            .take()
            .expect("the reply waited for");
        crate::hitch::note_wait(0);
        let d = t.elapsed();
        self.stats.reply(name, d);
        crate::hitch::add_time(crate::hitch::Count::ReplyWaitNs, d);
        crate::hitch::add(crate::hitch::Count::ReplyWaits, 1);
        reply
    }

    /// [`Stream::submit_later`] on this runner: the command handed over with its reply wanted, not waited
    /// for.
    fn submit_later(&mut self, cmd: Cmd<Data<'_>>) {
        if self.shared.dead.load(Ordering::Relaxed) {
            drop(stopped(&self.shared, lock(&self.shared.queue)));
        }
        if self.settings.check {
            self.encoded.clear();
            wire::encode(&cmd, &mut self.encoded);
            self.hash = wire::hash(self.hash, &self.encoded);
        }
        self.stats.commands += 1;
        self.later_name = cmd.name();
        self.chunk.push(cmd);
        self.chunk.reply_wanted = true;
        self.hand_over(false);
        self.later = true;
    }

    /// [`Stream::take_later`] on this runner: the reply taken aside, else the one on its way, waited for.
    fn take_later(&mut self) -> Option<Reply> {
        if let Some(reply) = self.later_reply.take() {
            return Some(reply);
        }
        if !std::mem::take(&mut self.later) {
            return None;
        }
        Some(self.reply(self.later_name))
    }

    /// The chunk being recorded goes to the render thread (waking it if it sleeps); past the
    /// queue's limit, waits until the render thread has carried out half of it, except while a
    /// cut is open (`holding`): main's chunks after the cut wait for the drawing side, which must
    /// not wait for main.
    fn hand_over(&mut self, holding: bool) {
        // A stopped render thread stops the caller here even with nothing to hand over (a caller
        // polling for a result the render thread will never give would spin otherwise).
        if self.shared.dead.load(Ordering::Relaxed) {
            drop(stopped(&self.shared, lock(&self.shared.queue)));
        }
        if self.chunk.is_empty() {
            return;
        }
        if self.settings.check {
            self.chunk.check = Some(self.hash);
        }
        let (wake, full) = {
            let mut q = lock(&self.shared.queue);
            q = stopped(&self.shared, q);
            let next = q.free.pop().unwrap_or_default();
            let chunk = std::mem::replace(&mut self.chunk, next);
            q.queued_bytes += chunk.bytes;
            q.chunks.push_back(chunk);
            q.handed += 1;
            (
                q.renderer_sleeps,
                q.queued_bytes > self.settings.max_queued_bytes
                    || q.chunks.len() > self.settings.max_queued_chunks,
            )
        };
        self.stats.chunks += 1;
        if wake {
            self.shared.work.notify_one();
        }
        if full && !holding {
            let (bytes, chunks) = (
                self.settings.max_queued_bytes / 2,
                self.settings.max_queued_chunks / 2,
            );
            crate::hitch::note_wait(3);
            let t = Instant::now();
            drop(self.wait(|q| q.queued_bytes <= bytes && q.chunks.len() <= chunks));
            crate::hitch::note_wait(0);
            let d = t.elapsed();
            self.stats.full.add(d);
            crate::hitch::add_time(crate::hitch::Count::QueueFullNs, d);
        }
    }

    /// Main's cut: what is recorded goes over, then the cut's mark, which the render thread
    /// stops at to carry out the slot.
    fn cut(&mut self, id: u64) -> SlotThreaded {
        self.hand_over(false);
        self.cut_presents = self.presents;
        {
            let mut q = lock(&self.shared.queue);
            q = stopped(&self.shared, q);
            let mut mark = q.free.pop().unwrap_or_default();
            mark.cut = Some(id);
            if self.settings.check {
                mark.check = Some(self.hash);
            }
            q.chunks.push_back(mark);
            q.handed += 1;
            q.slots.push_back(SlotQueue {
                cut: id,
                ..SlotQueue::default()
            });
        }
        self.shared.work.notify_one();
        SlotThreaded {
            cut: id,
            shared: Arc::clone(&self.shared),
            chunk: Chunk::default(),
            settings: self.settings.clone(),
            hash: wire::HASH_START,
            encoded: Vec::new(),
        }
    }

    fn wait(&self, ready: impl FnMut(&Queue) -> bool) -> MutexGuard<'_, Queue> {
        wait_for(&self.shared, ready)
    }
}

/// The drawing side's recording into the threaded runner's slot.
struct SlotThreaded {
    cut: u64,
    shared: Arc<Shared>,
    chunk: Chunk,
    settings: Settings,
    /// `check`: the hash of the slot's commands (from the cut on).
    hash: u64,
    encoded: Vec<u8>,
}

impl SlotThreaded {
    fn submit(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
        if self.shared.dead.load(Ordering::Relaxed) {
            drop(stopped(&self.shared, lock(&self.shared.queue)));
        }
        if self.settings.check {
            self.encoded.clear();
            wire::encode(&cmd, &mut self.encoded);
            self.hash = wire::hash(self.hash, &self.encoded);
        }
        let sync = cmd.is_sync();
        self.chunk.push(cmd);
        if sync {
            self.chunk.reply_wanted = true;
            self.hand_over();
            let cut = self.cut;
            // Nothing once the stream went on without the slot (a reply given is still taken).
            wait_for(&self.shared, |q| {
                q.slots
                    .iter()
                    .find(|s| s.cut == cut)
                    .map_or(true, |s| s.reply.is_some() || s.gone)
            })
            .slots
            .iter_mut()
            .find(|s| s.cut == cut)
            .and_then(|s| s.reply.take())
            .unwrap_or(Reply::None)
        } else {
            if self.chunk.len() >= self.settings.chunk_commands
                || self.chunk.bytes >= self.settings.chunk_bytes
            {
                self.hand_over();
            }
            Reply::None
        }
    }

    /// The slot's chunk goes to the render thread; past the queue's limit, waits until the render
    /// thread has carried out half of the slot's (it does once it reaches the cut, which needs
    /// nothing of main's after it). Dropped once the stream went on without the slot.
    fn hand_over(&mut self) {
        if self.shared.dead.load(Ordering::Relaxed) {
            drop(stopped(&self.shared, lock(&self.shared.queue)));
        }
        if self.chunk.is_empty() {
            return;
        }
        if self.settings.check {
            self.chunk.check = Some(self.hash);
        }
        let (wake, full) = {
            let mut q = lock(&self.shared.queue);
            q = stopped(&self.shared, q);
            if q.open_slot(self.cut).is_none() {
                self.chunk.clear();
                return;
            }
            let next = q.free.pop().unwrap_or_default();
            let chunk = std::mem::replace(&mut self.chunk, next);
            let renderer_sleeps = q.renderer_sleeps;
            let slot = q.slot(self.cut);
            slot.bytes += chunk.bytes;
            slot.chunks.push_back(chunk);
            (
                renderer_sleeps,
                slot.bytes > self.settings.max_queued_bytes
                    || slot.chunks.len() > self.settings.max_queued_chunks,
            )
        };
        if wake {
            self.shared.work.notify_one();
        }
        if full {
            let (bytes, chunks) = (
                self.settings.max_queued_bytes / 2,
                self.settings.max_queued_chunks / 2,
            );
            let cut = self.cut;
            drop(wait_for(&self.shared, |q| {
                q.slots.iter().find(|s| s.cut == cut).map_or(true, |s| {
                    s.gone || (s.bytes <= bytes && s.chunks.len() <= chunks)
                })
            }));
        }
    }

    fn close(&mut self) {
        // A stopped render thread: nothing more to hand over (and no panic in a drop).
        if !self.shared.dead.load(Ordering::Relaxed) {
            self.hand_over();
        }
        // Not found only after the render thread stopped (its slots dropped).
        if let Some(slot) = lock(&self.shared.queue)
            .slots
            .iter_mut()
            .find(|s| s.cut == self.cut)
        {
            slot.closed = true;
        }
        self.shared.work.notify_one();
    }
}

/// Stops the recording thread with the render thread's reason when it stopped; parks it for good
/// (the lock let go first) when the process is ending ([`stop_render_at_exit`]).
fn stopped<'a>(shared: &Shared, q: MutexGuard<'a, Queue>) -> MutexGuard<'a, Queue> {
    if shared.ending.load(Ordering::SeqCst) {
        drop(q);
        loop {
            std::thread::park();
        }
    }
    if let Some(why) = &q.dead {
        panic!("the render thread stopped: {why}");
    }
    q
}

impl Drop for Threaded {
    /// What is recorded is carried out, then the render thread ends. Once the stop at the
    /// process's end has begun ([`stop_render_at_exit`]), nothing more is handed over: the chunk
    /// in hand is left undone, as the queued ones are.
    fn drop(&mut self) {
        {
            let mut q = lock(&self.shared.queue);
            if q.dead.is_none()
                && !self.shared.ending.load(Ordering::SeqCst)
                && !self.chunk.is_empty()
            {
                if self.settings.check {
                    self.chunk.check = Some(self.hash);
                }
                let chunk = std::mem::take(&mut self.chunk);
                q.queued_bytes += chunk.bytes;
                q.chunks.push_back(chunk);
                q.handed += 1;
            }
            q.closing = true;
        }
        self.shared.work.notify_one();
        let thread = self
            .shared
            .thread
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(thread) = thread {
            let _ = thread.join();
        }
    }
}

/// Carries `chunk`'s commands out on `backend`; its reply (the last command's). `hash`: the
/// carried-out hash of its side, checked against the chunk's recorded one.
fn carry_out(chunk: &Chunk, backend: &mut dyn Backend, check: bool, hash: &mut u64) -> Reply {
    let mut encoded = Vec::new();
    let mut last = Reply::None;
    for i in 0..chunk.len() {
        let cmd = chunk.get(i);
        if check {
            encoded.clear();
            wire::encode(&cmd, &mut encoded);
            *hash = wire::hash(*hash, &encoded);
        }
        last = backend.execute(cmd);
    }
    if chunk.check.is_some_and(|recorded| recorded != *hash) {
        panic!("NV_D3D9_STREAM_CHECK: the commands carried out differ from the commands recorded");
    }
    last
}

/// The render thread stops: `panic`'s message is the recording side's reason.
fn die(shared: &Shared, mut q: MutexGuard<'_, Queue>, panic: &(dyn std::any::Any + Send)) {
    q.dead = Some(panic_message(panic));
    q.chunks.clear();
    q.slots.clear();
    shared.dead.store(true, Ordering::Relaxed);
    drop(q);
    shared.progress.notify_all();
}

/// The render thread: carries the chunks out in order until the stream closes, a cut's slot where
/// its mark is. A panic of the backend is kept as the reason the recording side stops with.
fn render(shared: &Shared, mut backend: Box<dyn Backend>, check: bool) {
    let mut hash = wire::HASH_START;
    loop {
        let mut chunk = {
            let mut q = lock(&shared.queue);
            loop {
                if let Some(chunk) = q.chunks.pop_front() {
                    break chunk;
                }
                if q.closing {
                    return;
                }
                // Nothing queued: the backend's idle work (outside the lock), then a sleep until
                // the next chunk, or a short one while the backend has more of it.
                drop(q);
                // Its time counted whole, apart from the commands' (its calls only by the longest).
                let idled = crate::hitch::timing().then(Instant::now);
                let idle =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| backend.idle()));
                if let Some(t) = idled {
                    crate::hitch::add_time(crate::hitch::Count::RenderIdleNs, t.elapsed());
                }
                crate::hitch::publish_idle();
                q = lock(&shared.queue);
                let more = match idle {
                    Ok(again) => again,
                    Err(panic) => return die(shared, q, &*panic),
                };
                if !q.chunks.is_empty() || q.closing {
                    continue;
                }
                q.renderer_sleeps = true;
                q = if more {
                    shared
                        .work
                        .wait_timeout(q, IDLE_POLL)
                        .unwrap_or_else(PoisonError::into_inner)
                        .0
                } else {
                    // Until a chunk comes or the stream closes: a wake-up with neither (the system
                    // may wake a sleeper for nothing) gives the idle work no turn it did not ask for.
                    shared
                        .work
                        .wait_while(q, |q| q.chunks.is_empty() && !q.closing)
                        .unwrap_or_else(PoisonError::into_inner)
                };
                q.renderer_sleeps = false;
            }
        };
        if let Some(cut) = chunk.cut {
            if !carry_out_slot(shared, &mut *backend, check, cut) {
                return;
            }
        }
        let started = Instant::now();
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            carry_out(&chunk, &mut *backend, check, &mut hash)
        }));
        let busy = started.elapsed();
        // Counted before the chunk is marked done: a Present in it wakes main, whose frame the counts belong to.
        if crate::hitch::timing() {
            crate::hitch::add_time(crate::hitch::Count::RenderBusyNs, busy);
        }
        crate::hitch::publish();
        let mut q = lock(&shared.queue);
        q.busy += busy;
        match outcome {
            Ok(reply) => {
                q.queued_bytes -= chunk.bytes;
                q.presents_done += chunk.presents;
                if chunk.presents > 0 {
                    q.present_done = Some((q.presents_done, Instant::now()));
                }
                if chunk.reply_wanted {
                    q.reply = Some(reply);
                }
                q.done += 1;
                chunk.clear();
                if q.free.len() < FREE_CHUNKS {
                    q.free.push(chunk);
                }
            }
            Err(panic) => return die(shared, q, &*panic),
        }
        let wake = q.waiters > 0;
        drop(q);
        if wake {
            shared.progress.notify_all();
        }
    }
}

/// At a cut's mark: the slot's chunks carried out as the drawing side hands them over, until it
/// is closed. False when the render thread stopped (a panic) or the stream closed meanwhile.
fn carry_out_slot(shared: &Shared, backend: &mut dyn Backend, check: bool, cut: u64) -> bool {
    let mut hash = wire::HASH_START;
    loop {
        let mut chunk = {
            let mut q = lock(&shared.queue);
            #[cfg(test)]
            if std::mem::take(&mut q.fail_at_mark) {
                panic!("a test's panic in the render thread's slot bookkeeping");
            }
            loop {
                let closing = q.closing;
                let slot = q
                    .slots
                    .front_mut()
                    .filter(|s| s.cut == cut)
                    .expect("the cut's slot is the oldest on the queue at its mark");
                if let Some(chunk) = slot.chunks.pop_front() {
                    break chunk;
                }
                if slot.closed {
                    q.slots.pop_front();
                    q.cut_done = Some((cut, Instant::now()));
                } else if closing {
                    // The stream closes before the slot does: main's commands after the mark go
                    // on without the rest of it (the entry stays for a reply not yet taken).
                    slot.gone = true;
                } else {
                    q.renderer_sleeps = true;
                    let waited = crate::hitch::timing().then(Instant::now);
                    q = shared.work.wait(q).unwrap_or_else(PoisonError::into_inner);
                    q.renderer_sleeps = false;
                    if let Some(t) = waited {
                        crate::hitch::add_time(crate::hitch::Count::SlotWaitNs, t.elapsed());
                    }
                    continue;
                }
                let wake = q.waiters > 0;
                drop(q);
                if wake {
                    shared.progress.notify_all();
                }
                return true;
            }
        };
        let started = Instant::now();
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            carry_out(&chunk, backend, check, &mut hash)
        }));
        let busy = started.elapsed();
        if crate::hitch::timing() {
            crate::hitch::add_time(crate::hitch::Count::RenderBusyNs, busy);
        }
        crate::hitch::publish();
        let mut q = lock(&shared.queue);
        q.busy += busy;
        match outcome {
            Ok(reply) => {
                let slot = q.slot(cut);
                slot.bytes -= chunk.bytes;
                if chunk.reply_wanted {
                    slot.reply = Some(reply);
                }
                chunk.clear();
                if q.free.len() < FREE_CHUNKS {
                    q.free.push(chunk);
                }
            }
            Err(panic) => {
                die(shared, q, &*panic);
                return false;
            }
        }
        let wake = q.waiters > 0;
        drop(q);
        if wake {
            shared.progress.notify_all();
        }
    }
}

/// A panic's message.
pub(crate) fn panic_message(panic: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = panic.downcast_ref::<&str>() {
        s.to_string()
    } else if let Some(s) = panic.downcast_ref::<String>() {
        s.clone()
    } else {
        "a panic without a message".to_string()
    }
}

/// `NV_RENDER_THREAD_STATS`: counted on the recording side, printed once a second.
#[derive(Default)]
struct Stats {
    on: bool,
    since: Option<Instant>,
    busy_before: Duration,
    frames: u64,
    commands: u64,
    chunks: u64,
    present: Waits,
    /// The waits for replies, by command.
    replies: Vec<(&'static str, Waits)>,
    /// The layer's events ([`Stream::note`]), by name.
    events: Vec<(&'static str, u64)>,
    full: Waits,
}

/// Time spent waiting, and how many waits.
#[derive(Default)]
struct Waits {
    count: u64,
    time: Duration,
}

impl Waits {
    fn add(&mut self, t: Duration) {
        self.count += 1;
        self.time += t;
    }

    fn per_frame(&self, frames: f64) -> String {
        format!(
            "{:.3} ms ({:.2})",
            self.time.as_secs_f64() * 1e3 / frames,
            self.count as f64 / frames
        )
    }
}

impl Stats {
    fn note(&mut self, what: &'static str) {
        if !self.on {
            return;
        }
        match self.events.iter_mut().find(|(n, _)| *n == what) {
            Some((_, count)) => *count += 1,
            None => self.events.push((what, 1)),
        }
    }

    fn reply(&mut self, name: &'static str, t: Duration) {
        if !self.on {
            return;
        }
        match self.replies.iter_mut().find(|(n, _)| *n == name) {
            Some((_, w)) => w.add(t),
            None => {
                let mut w = Waits::default();
                w.add(t);
                self.replies.push((name, w));
            }
        }
    }

    fn frame(&mut self, shared: &Shared) {
        if !self.on {
            return;
        }
        self.frames += 1;
        let now = Instant::now();
        let since = *self.since.get_or_insert(now);
        let elapsed = now - since;
        if elapsed < Duration::from_secs(1) {
            return;
        }
        let busy = lock(&shared.queue).busy;
        let frames = self.frames as f64;
        let replies = if self.replies.is_empty() {
            "none".to_string()
        } else {
            self.replies
                .iter()
                .map(|(n, w)| format!("{n} {}", w.per_frame(frames)))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let events: String = self
            .events
            .iter()
            .map(|(n, count)| format!("; {n} {:.2} a frame", *count as f64 / frames))
            .collect();
        eprintln!(
            "NV_RENDER_THREAD: {:.1} frames/s; a frame: {:.0} commands in {:.1} chunks, render \
             thread busy {:.3} ms; the recording thread waited a frame: at Present {}, on a full \
             queue {}, for replies: {replies}{events}",
            frames / elapsed.as_secs_f64(),
            self.commands as f64 / frames,
            self.chunks as f64 / frames,
            (busy - self.busy_before).as_secs_f64() * 1e3 / frames,
            self.present.per_frame(frames),
            self.full.per_frame(frames),
        );
        *self = Stats {
            on: true,
            since: Some(now),
            busy_before: busy,
            ..Stats::default()
        };
    }
}
